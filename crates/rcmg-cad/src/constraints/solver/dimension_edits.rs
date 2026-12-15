//! 只改长度值的局部事务。图关联保持不变，只暂存命中区域的几何和被改的约束。
use super::{ConstraintError, ConstraintSolveWorkspace, ConstraintSolver, SolveResult};
use crate::constraints::Constraint;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

impl ConstraintSolver {
    /// 按原约束索引批量修改长度（m），使用上一次成功解和调用方工作区，只求解受影响区域。
    ///
    /// 支持距离、轴向距离、点线/平行/点曲线距离、半径、直径、弧长、弓高和曲线长度。
    /// 轴向距离可带符号。空批、重复、越界、非长度及非法值在写入前拒绝。
    /// 求解错误或任一区域不收敛时整批回滚。此时返回的诊断指向候选解，实体仍为原解。
    /// 本方法不更改图版本，不验证未触及的区域。
    pub fn solve_length_edits(
        &mut self,
        edits: &[(usize, f32)],
        workspace: &mut ConstraintSolveWorkspace,
    ) -> Result<SolveResult, ConstraintError> {
        use ConstraintError::InvalidInput;
        if edits.is_empty() {
            return Err(InvalidInput("长度编辑不能为空"));
        }
        let mut replacements = BTreeMap::new();
        for &(index, value) in edits {
            let mut next = self
                .constraints
                .get(index)
                .ok_or(InvalidInput("长度约束索引越界"))?
                .clone();
            match &mut next {
                Constraint::Distance { distance, .. } if value >= 0. => *distance = value,
                Constraint::Distance { .. } => return Err(InvalidInput("点距不能为负")),
                Constraint::DistanceX { distance, .. }
                | Constraint::DistanceY { distance, .. }
                | Constraint::DistanceZ { distance, .. }
                | Constraint::PointLineDistancePoints { distance, .. }
                | Constraint::ParallelDistancePoints { distance, .. }
                | Constraint::PointCurveDistance { distance, .. } => *distance = value,
                Constraint::Radius { radius, .. } => *radius = value,
                Constraint::Diameter { diameter, .. } => *diameter = value,
                Constraint::ArcLength { length, .. }
                | Constraint::ArcLengthPoints { length, .. }
                | Constraint::CurveLength { length, .. } => *length = value,
                Constraint::ArcSagittaPoints { sagitta_m, .. } => *sagitta_m = value,
                _ => return Err(InvalidInput("约束不含可编辑长度")),
            }
            if let Some(message) = next.validation_error(&self.entities) {
                return Err(ConstraintError::InvalidConstraint(message));
            }
            if replacements.insert(index, next).is_some() {
                return Err(InvalidInput("重复的长度约束索引"));
            }
        }
        self.graph.synchronize_regions();
        workspace.synchronize_revision(self.graph.revision());
        let regions = self
            .graph
            .regions()
            .iter()
            .filter(|r| {
                r.constraint_indices
                    .iter()
                    .any(|i| replacements.contains_key(i))
            })
            .cloned()
            .collect::<Vec<_>>();
        let before = regions
            .iter()
            .flat_map(|r| r.entity_ids.iter())
            .map(|id| (*id, self.entities[id.0].clone()))
            .collect::<Vec<_>>();
        for (&i, candidate) in &mut replacements {
            core::mem::swap(&mut self.constraints[i], candidate);
        }
        let result = self
            .solve_selected_regions(&regions, workspace, &[])
            .map(super::region_results::aggregate_regions);
        if !matches!(&result, Ok(report) if report.converged) {
            for (i, original) in replacements {
                self.constraints[i] = original;
            }
            for (id, original) in before {
                self.entities[id.0] = original;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constraints::{EntityId, GeometricEntity as E};
    use rcmg_core::XYZ;

    fn pair(s: &mut ConstraintSolver, fixed: bool) -> EntityId {
        let a = s.add_entity(E::Point(XYZ::ZERO));
        let b = s.add_entity(E::Point(XYZ::X));
        s.fix_entity(a);
        if fixed {
            s.fix_entity(b);
        }
        s.add_constraint(Constraint::Distance {
            entity_a: a,
            entity_b: b,
            distance: 1.,
        })
        .unwrap();
        b
    }
    fn x(s: &ConstraintSolver, id: EntityId) -> f32 {
        let Some(E::Point(p)) = s.get_entity(id) else {
            panic!()
        };
        p.x
    }
    #[test]
    fn local_edits_keep_topology_and_batch_failure_restores_all_regions() {
        let mut solver = ConstraintSolver::new();
        let a = pair(&mut solver, false);
        let b = pair(&mut solver, true);
        let revision = solver.graph.revision();
        let mut w = ConstraintSolveWorkspace::default();
        for i in 1..=64 {
            let length = 1. + i as f32 / 128.;
            let report = solver.solve_length_edits(&[(0, length)], &mut w).unwrap();
            assert!(report.converged);
            assert_eq!(report.region_count, 1);
            assert_eq!(report.region_diagnostics[0].constraint_indices, [0]);
            assert!((x(&solver, a) - length).abs() < 1e-4);
        }
        let last = x(&solver, a);
        let failed = solver
            .solve_length_edits(&[(0, 2.), (1, 3.)], &mut w)
            .unwrap();
        assert!(!failed.converged);
        assert_eq!(failed.region_count, 2);
        assert!(
            failed
                .constraint_residuals
                .iter()
                .any(|r| r.constraint_index == 1 && r.residual > 0.1)
        );
        assert_eq!(x(&solver, a), last);
        assert_eq!(x(&solver, b), 1.);
        assert!(solver.solve().unwrap().converged);
        assert!((x(&solver, a) - 1.5).abs() < 1e-4);
        assert_eq!(solver.graph.revision(), revision);
        assert!(
            solver
                .solve_length_edits(&[(0, 1.2)], &mut w)
                .unwrap()
                .converged
        );
    }

    #[test]
    fn invalid_batch_never_partially_updates_dimensions() {
        let mut s = ConstraintSolver::new();
        let a = pair(&mut s, false);
        s.add_constraint(Constraint::Fixed { entity: a }).unwrap();
        let mut w = ConstraintSolveWorkspace::default();
        for edits in [
            &[][..],
            &[(0, 2.), (0, 1.)],
            &[(0, 2.), (4, 1.)],
            &[(0, 2.), (1, 3.)],
            &[(0, -1.)],
            &[(0, f32::NAN)],
            &[(0, f32::INFINITY)],
        ] {
            assert!(s.solve_length_edits(edits, &mut w).is_err());
            assert!(s.solve().unwrap().converged);
            assert_eq!(x(&s, a), 1.);
        }
    }

    #[test]
    fn local_rank_and_fixed_counts_exclude_other_free_regions() {
        let mut s = ConstraintSolver::new();
        let first = pair(&mut s, false);
        pair(&mut s, false);
        let all = s.solve().unwrap().dof_analysis;
        assert_eq!(
            (all.total_dof, all.fixed_dof, all.remaining_dof),
            (12, 6, 4)
        );
        let mut w = ConstraintSolveWorkspace::default();
        for local in [
            s.solve_length_edits(&[(0, 1.2)], &mut w).unwrap(),
            s.solve_affected(&[first]).unwrap(),
        ] {
            let r = local.dof_analysis;
            assert_eq!(
                (r.total_dof, r.fixed_dof, r.jacobian_rank, r.remaining_dof),
                (6, 3, 1, 2)
            );
            assert_eq!(local.region_count, 1);
        }
        assert_eq!(s.solve().unwrap().dof_analysis, all);
    }
}
