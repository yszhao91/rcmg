//! 固定件驱动的装配图顺序求解计划。

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};

use super::*;

#[derive(Clone, Copy)]
struct PlannedMate {
    index: usize,
    temporary_anchor: Option<ComponentId>,
}

impl AssemblySolver {
    /// 从固定件沿配合图向外传播，避免链式装配的下游修正反复破坏上游结果。
    pub(super) fn solve_sequential(
        &self,
        assembly: &mut Assembly,
    ) -> AssemblyResult<SolverResult> {
        let mates = assembly
            .get_all_mates()
            .into_iter()
            .filter(|mate| mate.enabled && assembly.is_mate_effectively_enabled(mate.id))
            .cloned()
            .collect::<Vec<_>>();
        let fixed = assembly
            .get_all_components()
            .iter()
            .filter(|component| {
                component.is_fixed && !assembly.is_component_effectively_suppressed(component.id)
            })
            .map(|component| component.id)
            .collect::<Vec<_>>();
        let plan = build_plan(&mates, &fixed);
        let mut max_residual = f32::INFINITY;

        for iteration in 1..=self.params.max_iterations {
            max_residual = 0.0;
            for entry in &plan {
                let mate = &mates[entry.index];
                let mut residual =
                    self.solve_planned_mate(assembly, mate, entry.temporary_anchor)?;
                if entry.temporary_anchor.is_some() {
                    for _ in 1..self.params.max_iterations {
                        if residual <= self.mate_effective_tolerance(assembly, mate)? {
                            break;
                        }
                        residual =
                            self.solve_planned_mate(assembly, mate, entry.temporary_anchor)?;
                    }
                }
                max_residual = max_residual.max(residual);
            }
            let tolerance = self.tolerance_report(assembly)?;
            if max_residual <= tolerance.effective {
                return Ok(SolverResult {
                    converged: true,
                    iterations: iteration,
                    max_residual,
                    component_transforms: self.collect_transforms(assembly),
                    tolerance,
                });
            }
        }

        let tolerance = self.tolerance_report(assembly)?;
        Ok(SolverResult {
            converged: false,
            iterations: self.params.max_iterations,
            max_residual,
            component_transforms: self.collect_transforms(assembly),
            tolerance,
        })
    }

    fn solve_planned_mate(
        &self,
        assembly: &mut Assembly,
        mate: &MateConstraint,
        temporary_anchor: Option<ComponentId>,
    ) -> AssemblyResult<f32> {
        let Some(anchor) = temporary_anchor else {
            return self.solve_single_mate(assembly, mate);
        };
        let was_fixed = assembly
            .get_component(anchor)
            .ok_or(AssemblyError::ComponentNotFound(anchor))?
            .is_fixed;
        if !was_fixed {
            assembly
                .get_component_mut(anchor)
                .ok_or(AssemblyError::ComponentNotFound(anchor))?
                .is_fixed = true;
        }
        let result = self.solve_single_mate(assembly, mate);
        if !was_fixed {
            assembly
                .get_component_mut(anchor)
                .ok_or(AssemblyError::ComponentNotFound(anchor))?
                .is_fixed = false;
        }
        result
    }
}

/// 生成树边按固定根向外求解；闭环、冗余和断开边保留原始次序执行通用修正。
fn build_plan(mates: &[MateConstraint], fixed: &[ComponentId]) -> Vec<PlannedMate> {
    let mut adjacency = BTreeMap::<ComponentId, Vec<usize>>::new();
    for (index, mate) in mates.iter().enumerate() {
        if let Some((first, second)) = component_pair(mate) {
            adjacency.entry(first).or_default().push(index);
            if second != first {
                adjacency.entry(second).or_default().push(index);
            }
        }
    }

    let mut anchored = fixed.iter().copied().collect::<BTreeSet<_>>();
    let mut queue = fixed.iter().copied().collect::<VecDeque<_>>();
    let mut tree_edges = BTreeMap::<usize, ComponentId>::new();
    let mut tree_order = Vec::new();
    while let Some(anchor) = queue.pop_front() {
        for &index in adjacency.get(&anchor).into_iter().flatten() {
            if tree_edges.contains_key(&index) {
                continue;
            }
            let Some((first, second)) = component_pair(&mates[index]) else {
                continue;
            };
            let child = if first == anchor { second } else { first };
            if child == anchor || anchored.contains(&child) {
                continue;
            }
            anchored.insert(child);
            queue.push_back(child);
            tree_edges.insert(index, anchor);
            tree_order.push(index);
        }
    }

    let mut result = Vec::with_capacity(mates.len());
    result.extend(tree_order.into_iter().map(|index| PlannedMate {
        index,
        temporary_anchor: tree_edges.get(&index).copied(),
    }));
    result.extend(
        (0..mates.len())
            .filter(|index| !tree_edges.contains_key(index))
            .map(|index| PlannedMate {
                index,
                temporary_anchor: None,
            }),
    );
    result
}

fn component_pair(mate: &MateConstraint) -> Option<(ComponentId, ComponentId)> {
    Some((
        mate.entities.first()?.component_id(),
        mate.entities.get(1)?.component_id(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_root_chain_is_planned_before_cycle_edges() {
        let component = ComponentId::new;
        let mate = |first, second| {
            MateConstraint::new_distance(
                MateEntity::planar_face(component(first), 1),
                MateEntity::planar_face(component(second), 1),
                10.0,
                Alignment::Aligned,
            )
        };
        let mates = vec![mate(2, 3), mate(1, 2), mate(3, 1)];
        let plan = build_plan(&mates, &[component(1)]);

        assert_eq!(plan.len(), 3);
        assert_eq!(plan[0].temporary_anchor, Some(component(1)));
        let first_cycle_edge = plan
            .iter()
            .position(|entry| entry.temporary_anchor.is_none())
            .expect("闭环必须保留一条通用修正边");
        assert_eq!(first_cycle_edge, 2);
        assert!(plan[..first_cycle_edge]
            .iter()
            .all(|entry| entry.temporary_anchor.is_some()));
    }
}
