//! 单操作数交线映射的计划态与激活态注册表。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::BRepTopology;

use super::mapping_views::same_authoritative_mapping;
use crate::{
    ExactIntersectionGraph, FaceFragmentLineage, FaceFragmentLineageError,
    MaterializedIntersectionEdge,
    exact_numeric_tolerance::{accumulated_tolerance_budget, same_parameter_ulp},
};
use crate::exact_face_fragment_lineage::boundary_reuse::{
    BoundaryOwner, leaf_boundary_owners,
};

/// 预排列映射参与复用和切边迁移，但只有被链消费后才参与陈旧审计与最终输出。
pub(super) struct OperandMappingRegistry {
    mappings: Vec<MaterializedIntersectionEdge>,
    active: Vec<bool>,
}

impl OperandMappingRegistry {
    pub(super) fn with_planned(planned: Vec<MaterializedIntersectionEdge>) -> Self {
        let active = alloc::vec![false; planned.len()];
        Self {
            mappings: planned,
            active,
        }
    }

    pub(super) fn mappings(&self) -> &[MaterializedIntersectionEdge] {
        &self.mappings
    }

    pub(super) fn mappings_mut(&mut self) -> &mut Vec<MaterializedIntersectionEdge> {
        &mut self.mappings
    }

    pub(super) fn active_mask(&self) -> &[bool] {
        &self.active
    }

    /// 普通面分裂也可能替换边界所有者；失效的计划缓存必须在下次复用前剔除。
    ///
    /// 激活映射属于已提交的事务事实，禁止在这里静默删除，后续陈旧审计会要求
    /// 权威交线图重放。计划映射仅用于加速未来边界复用，失效后回退几何认证即可。
    pub(super) fn refresh_plans(
        &mut self,
        topology: &BRepTopology,
        graph: &ExactIntersectionGraph,
        lineages: &[FaceFragmentLineage],
        tolerance: f32,
    ) -> Result<(), FaceFragmentLineageError> {
        let mut owner_cache = Vec::<(crate::IntersectionFaceRef, Vec<BoundaryOwner>)>::new();
        let mut invalid = Vec::new();
        for (index, mapping) in self.mappings.iter().enumerate() {
            if self.active[index] {
                continue;
            }
            let source_face = mapping.source_face;
            let owner_position = match owner_cache
                .iter()
                .position(|(face, _)| *face == source_face)
            {
                Some(position) => position,
                None => {
                    let Some(lineage) = lineages
                        .iter()
                        .find(|lineage| lineage.source_face == source_face)
                    else {
                        invalid.push(index);
                        continue;
                    };
                    owner_cache.push((source_face, leaf_boundary_owners(topology, lineage)?));
                    owner_cache.len() - 1
                }
            };
            if !mapping_owner_is_current(
                topology,
                graph,
                mapping,
                &owner_cache[owner_position].1,
            ) {
                invalid.push(index);
            }
        }
        if invalid.is_empty() {
            return Ok(());
        }
        let mut rebound = 0_usize;
        let mut discarded = 0_usize;
        for index in invalid.into_iter().rev() {
            let source_face = self.mappings[index].source_face;
            let Some(owner_position) = owner_cache
                .iter()
                .position(|(face, _)| *face == source_face)
            else {
                self.mappings.remove(index);
                self.active.remove(index);
                discarded += 1;
                continue;
            };
            let owners = &owner_cache[owner_position].1;
            let replacement = recover_plan_owner(
                topology,
                graph,
                &self.mappings[index],
                owners,
                tolerance,
            );
            if let Some(owner) = replacement {
                let owner_range = topology.edges[owner.edge_id.0].parameter_range;
                let mapped_range = snap_range(self.mappings[index].brep_subrange, owner_range);
                if self.mappings[index].retarget_brep_edge(owner.edge_id, mapped_range) {
                    self.mappings[index].leaf_face = owner.leaf_face;
                    rebound += 1;
                    continue;
                }
            }
            self.mappings.remove(index);
            self.active.remove(index);
            discarded += 1;
        }
        trace_plan_refresh(rebound, discarded);
        Ok(())
    }

    /// 激活已有计划映射；几何扫描新发现的映射则直接插入为激活态。
    pub(super) fn activate_unique(
        &mut self,
        mappings: impl IntoIterator<Item = MaterializedIntersectionEdge>,
    ) {
        for mapping in mappings {
            if let Some(index) = self
                .mappings
                .iter()
                .position(|existing| same_authoritative_mapping(existing, &mapping))
            {
                self.active[index] = true;
                continue;
            }
            self.mappings.push(mapping);
            self.active.push(true);
        }
    }

    /// 普通面分裂生成的新映射从产生时即为激活态。
    pub(super) fn append_active(
        &mut self,
        mappings: impl IntoIterator<Item = MaterializedIntersectionEdge>,
    ) {
        for mapping in mappings {
            self.mappings.push(mapping);
            self.active.push(true);
        }
    }

    /// 完成事务时丢弃从未被当前操作数链消费的计划映射。
    pub(super) fn into_active(self) -> Vec<MaterializedIntersectionEdge> {
        self.mappings
            .into_iter()
            .zip(self.active)
            .filter_map(|(mapping, active)| active.then_some(mapping))
            .collect()
    }
}

fn mapping_owner_is_current(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    mapping: &MaterializedIntersectionEdge,
    owners: &[BoundaryOwner],
) -> bool {
    graph.edges.get(mapping.graph_edge.0).is_some()
        && owners.iter().any(|owner| {
            owner.edge_id == mapping.brep_edge
                && owner.leaf_face == mapping.leaf_face
                && topology
                    .get_edge(owner.edge_id)
                    .is_some_and(|edge| contains_range(edge.parameter_range, mapping.brep_subrange))
        })
}

fn recover_plan_owner(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    mapping: &MaterializedIntersectionEdge,
    owners: &[BoundaryOwner],
    tolerance: f32,
) -> Option<BoundaryOwner> {
    topology.get_edge(mapping.brep_edge)?;
    let mut recovered = None;
    for owner in owners {
        if !mapping_matches_owner(topology, graph, mapping, owner.edge_id, tolerance) {
            continue;
        }
        if recovered.is_some_and(|existing: BoundaryOwner| existing.edge_id != owner.edge_id) {
            return None;
        }
        recovered = Some(*owner);
    }
    recovered
}

fn mapping_matches_owner(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    mapping: &MaterializedIntersectionEdge,
    edge_id: rcmg_topo::EdgeId,
    tolerance: f32,
) -> bool {
    let Some(edge) = topology.get_edge(edge_id) else {
        return false;
    };
    let Some(graph_edge) = graph.edges.get(mapping.graph_edge.0) else {
        return false;
    };
    if !contains_range(edge.parameter_range, mapping.brep_subrange) {
        return false;
    }
    for fraction in [0.0_f32, 0.5, 1.0] {
        let graph_parameter = lerp(mapping.graph_subrange, fraction);
        let Some(brep_parameter) = mapping.brep_parameter_from_graph(graph_parameter) else {
            return false;
        };
        let graph_point = graph_edge.curve.evaluate(graph_parameter);
        let brep_point = rcmg_topo::evaluate_curve(&edge.curve, brep_parameter);
        let Some(budget) =
            accumulated_tolerance_budget(0.0, tolerance, graph_point, brep_point)
        else {
            return false;
        };
        if (graph_point - brep_point).length() > budget {
            return false;
        }
    }
    true
}

fn snap_range(requested: (f32, f32), owner: (f32, f32)) -> (f32, f32) {
    (
        snap_parameter(requested.0, owner),
        snap_parameter(requested.1, owner),
    )
}

fn snap_parameter(parameter: f32, owner: (f32, f32)) -> f32 {
    let low = owner.0.min(owner.1);
    let high = owner.0.max(owner.1);
    if parameter < low && same_parameter_ulp(parameter, low, 2) {
        low
    } else if parameter > high && same_parameter_ulp(parameter, high, 2) {
        high
    } else {
        parameter
    }
}

fn contains_range(container: (f32, f32), requested: (f32, f32)) -> bool {
    let low = container.0.min(container.1);
    let high = container.0.max(container.1);
    let requested_low = requested.0.min(requested.1);
    let requested_high = requested.0.max(requested.1);
    (requested_low >= low || same_parameter_ulp(requested_low, low, 2))
        && (requested_high <= high || same_parameter_ulp(requested_high, high, 2))
}

fn lerp(range: (f32, f32), fraction: f32) -> f32 {
    range.0 + (range.1 - range.0) * fraction
}

#[cfg(feature = "std")]
fn trace_plan_refresh(rebound: usize, discarded: usize) {
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG refreshed stale planned boundary mappings: rebound={rebound}, discarded={discarded}"
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_plan_refresh(_rebound: usize, _discarded: usize) {}

#[cfg(test)]
mod tests {
    use super::contains_range;

    #[test]
    fn owner_range_allows_transport_roundoff_but_rejects_real_overrun() {
        assert!(contains_range(
            (2.58614, 2.6842403),
            (2.60, 2.684_24),
        ));
        assert!(!contains_range(
            (2.58614, 2.6842403),
            (2.68424, 2.6844828),
        ));
    }
}
