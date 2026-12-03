//! 约束冲突、冗余和子集秩分析。

use alloc::vec::Vec;
use rcmg_constraints::{
    ConstraintRowGroup, GroupedRankAnalysisOptions, analyze_grouped_constraint_rank,
};

use super::super::types::{Constraint, EntityId, remap_constraint};
use super::conflict;
use super::diagnostics::{
    ConflictAnalysisOptions, ConstraintConflictAnalysis, ConstraintRankContribution,
    ConstraintRedundancyAnalysis,
};
use super::model::{ConstraintError, ConstraintSolver};
use super::problem::ConstraintProblem;
use super::structural_analysis;

impl ConstraintSolver {
    /// 按连通区域执行预算受控的 RCMG 子集最小冲突隔离。
    pub fn analyze_conflicts(
        &self,
        options: ConflictAnalysisOptions,
    ) -> Result<ConstraintConflictAnalysis, ConstraintError> {
        conflict::analyze(self, options)
    }

    /// 按失败连通区域提取不可再缩减的约束冲突集。
    ///
    /// 兼容 API 会合并各区域成员；需要最小性证据时使用 [`Self::analyze_conflicts`]。
    pub fn minimal_conflict_set(&self, tolerance: f32) -> Result<Vec<usize>, ConstraintError> {
        let analysis = self.analyze_conflicts(ConflictAnalysisOptions {
            tolerance,
            ..ConflictAnalysisOptions::default()
        })?;
        let mut indices = analysis
            .regions
            .into_iter()
            .flat_map(|region| region.conflict_indices)
            .collect::<Vec<_>>();
        indices.sort_unstable();
        indices.dedup();
        Ok(indices)
    }

    /// 按约束加入顺序执行 Jacobian 秩增量分析，返回不增加独立方程秩的约束索引。
    pub fn redundant_constraint_indices(&self) -> Result<Vec<usize>, ConstraintError> {
        Ok(self.analyze_redundancy()?.redundant_constraint_indices)
    }

    /// 使用 RCMG 分组 Jacobian 算法分析完整和部分冗余约束。
    pub fn analyze_redundancy(&self) -> Result<ConstraintRedundancyAnalysis, ConstraintError> {
        let mut fixed_entities = Vec::new();
        let mut duplicate_fixed = Vec::new();
        let mut global_indices = Vec::new();
        let mut constraints = Vec::new();
        for (index, constraint) in self.constraints.iter().enumerate() {
            if let Constraint::Fixed { entity } = constraint {
                if fixed_entities.contains(entity) {
                    duplicate_fixed.push(index)
                } else {
                    fixed_entities.push(*entity)
                }
            } else {
                global_indices.push(index);
                constraints.push(constraint.clone());
            }
        }
        let global_problem = ConstraintProblem::new(
            self.entities.clone(),
            constraints.clone(),
            &self.fixed_entity_ids,
        )?;
        let counts = global_problem.constraint_equation_counts()?;
        let structural = structural_analysis::analyze(
            &self.entities,
            &constraints,
            &global_indices,
            &counts,
            &self.fixed_entity_ids,
        )?;
        let mut graph = self.graph.clone();
        graph.synchronize_regions();
        let mut rank = 0;
        let mut equation_count = 0;
        let mut redundant_equations = 0;
        let mut independent = Vec::new();
        let mut redundant = Vec::new();
        let mut partial = Vec::new();
        let mut contributions = Vec::new();
        for region in graph.regions() {
            let mut global_to_local = alloc::vec![None; self.entities.len()];
            for (local, global) in region.entity_ids.iter().enumerate() {
                global_to_local[global.0] = Some(EntityId(local));
            }
            let local_entities = region
                .entity_ids
                .iter()
                .map(|id| self.entities[id.0].clone())
                .collect::<Vec<_>>();
            let mut local_constraints = region
                .constraint_indices
                .iter()
                .filter_map(|index| {
                    (!matches!(self.constraints[*index], Constraint::Fixed { .. }))
                        .then(|| {
                            remap_constraint(&self.constraints[*index], &global_to_local)
                                .map(|constraint| (*index, constraint))
                        })
                        .flatten()
                })
                .collect::<Vec<_>>();
            // 区域图只描述连通性，不承诺遍历顺序。分组秩的基选择具有明确
            // 优先级语义，必须恢复调用方的全局稳定插入顺序。
            local_constraints.sort_by_key(|(index, _)| *index);
            if local_constraints.is_empty() {
                continue;
            }
            let local_fixed = self
                .fixed_entity_ids
                .iter()
                .filter_map(|id| global_to_local.get(id.0).copied().flatten())
                .collect::<Vec<_>>();
            let problem = ConstraintProblem::new(
                local_entities,
                local_constraints
                    .iter()
                    .map(|(_, constraint)| constraint.clone())
                    .collect(),
                &local_fixed,
            )?;
            let state = problem.initial();
            let jacobian = problem.jacobian(&state, f64::from(self.params.finite_diff_step));
            let local_counts = problem.constraint_equation_counts()?;
            let groups = row_groups(&local_counts);
            let report = analyze_grouped_constraint_rank(
                &jacobian,
                &groups,
                problem.free_parameter_count(),
                GroupedRankAnalysisOptions::default(),
            )
            .map_err(|_| ConstraintError::NumericalFailure)?;
            let map = |indices: Vec<usize>| {
                indices
                    .into_iter()
                    .map(|index| local_constraints[index].0)
                    .collect::<Vec<_>>()
            };
            rank += report.rank;
            equation_count += report.equation_count;
            redundant_equations += report.redundant_equations;
            independent.extend(map(report.independent_group_indices));
            redundant.extend(map(report.redundant_group_indices));
            partial.extend(map(report.partially_redundant_group_indices));
            contributions.extend(report.contributions.into_iter().map(|item| {
                ConstraintRankContribution {
                    constraint_index: local_constraints[item.group_index].0,
                    equation_count: item.equation_count,
                    independent_equations: item.independent_equations,
                    redundant_equations: item.redundant_equations,
                }
            }));
        }
        redundant.extend(duplicate_fixed);
        independent.sort_unstable();
        redundant.sort_unstable();
        redundant.dedup();
        partial.sort_unstable();
        contributions.sort_by_key(|item| item.constraint_index);
        Ok(ConstraintRedundancyAnalysis {
            rank,
            equation_count,
            remaining_dof: global_problem.free_parameter_count().saturating_sub(rank),
            redundant_equations,
            independent_constraint_indices: independent,
            redundant_constraint_indices: redundant,
            partially_redundant_constraint_indices: partial,
            contributions,
            structural,
        })
    }
}

fn row_groups(counts: &[usize]) -> Vec<ConstraintRowGroup> {
    let mut first_row = 0;
    counts
        .iter()
        .map(|count| {
            let group = ConstraintRowGroup {
                first_row,
                row_count: *count,
            };
            first_row += count;
            group
        })
        .collect()
}
