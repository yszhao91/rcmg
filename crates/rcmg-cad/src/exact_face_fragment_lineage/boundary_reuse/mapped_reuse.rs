//! 已物化权威双区间映射驱动的确定性边界复用。

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::{collections::BTreeMap, vec::Vec};

use super::{
    BoundaryOwner,
    super::{
        BoundaryReuseResolution, CertifiedBoundaryReuse, FaceFragmentLineageError,
        boundary_partition::{add_interior_cut, rebuild_graph},
    },
};
use super::certified_matches::normalize_certified_matches;
use crate::{
    ExactIntersectionEdge, ExactIntersectionGraph, FaceIntersectionChain, IntersectionFaceRef,
    IntersectionMaterializeOptions, IntersectionOperand, MaterializedIntersectionEdge,
};

type MappingKey = (usize, usize, usize, usize, usize, usize, usize, usize);

/// 当前谱系边界所有者与历史映射的可增量查询视图。
pub(super) struct PreparedMappedReuse {
    boundaries_by_edge: Vec<Vec<BoundaryOwner>>,
    mappings_by_graph_edge: BTreeMap<usize, Vec<usize>>,
    mappings_by_identity: BTreeMap<MappingKey, Vec<usize>>,
}

impl PreparedMappedReuse {
    pub(super) fn build(
        topology: &rcmg_topo::BRepTopology,
        boundaries: &[BoundaryOwner],
        materialized: &[MaterializedIntersectionEdge],
        source_face: IntersectionFaceRef,
    ) -> Result<Self, FaceFragmentLineageError> {
        let mut boundaries_by_edge = alloc::vec![Vec::new(); topology.edges.len()];
        for boundary in boundaries {
            let Some(occurrences) = boundaries_by_edge.get_mut(boundary.edge_id.0) else {
                return Err(FaceFragmentLineageError::InvalidInput);
            };
            occurrences.push(*boundary);
        }
        let mut result = Self {
            boundaries_by_edge,
            mappings_by_graph_edge: BTreeMap::new(),
            mappings_by_identity: BTreeMap::new(),
        };
        result.extend_mappings(materialized, 0, source_face);
        Ok(result)
    }

    /// 物化注册表只追加时，仅索引新增后缀，避免每条链重复扫描历史前缀。
    pub(super) fn extend_mappings(
        &mut self,
        materialized: &[MaterializedIntersectionEdge],
        start: usize,
        source_face: IntersectionFaceRef,
    ) {
        for (index, mapping) in materialized.iter().enumerate().skip(start) {
            if mapping.source_face != source_face {
                continue;
            }
            self.mappings_by_graph_edge
                .entry(mapping.graph_edge.0)
                .or_default()
                .push(index);
            self.mappings_by_identity
                .entry(mapping_key(
                    mapping.parent_edge.0,
                    mapping.strand_id.0,
                    mapping.first_face,
                    mapping.second_face,
                ))
                .or_default()
                .push(index);
        }
    }

    /// 稳定权威图优先按当前边 ID 精确查询；图再次细分时才回退父谱系身份。
    fn candidate_mappings(&self, edge: &ExactIntersectionEdge) -> Option<&[usize]> {
        self.mappings_by_graph_edge
            .get(&edge.id.0)
            .or_else(|| {
                self.mappings_by_identity.get(&mapping_key(
                    edge.parent_edge.0,
                    edge.strand_id.0,
                    edge.first_face,
                    edge.second_face,
                ))
            })
            .map(Vec::as_slice)
    }
}

pub(super) fn resolve_mapped_reuse(
    topology: &mut rcmg_topo::BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    prepared: &PreparedMappedReuse,
    materialized: &[MaterializedIntersectionEdge],
    options: IntersectionMaterializeOptions,
) -> Result<Option<BoundaryReuseResolution>, FaceFragmentLineageError> {
    let mut cuts = alloc::vec![Vec::<f32>::new(); graph.edges.len()];
    let mut records = Vec::<CertifiedBoundaryReuse>::new();
    if prepared.mappings_by_identity.is_empty() {
        return Ok(None);
    }
    for ordered in &chain.ordered_edges {
        let edge = graph
            .edges
            .get(ordered.edge_id.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let mut matches = Vec::new();
        let Some(candidate_mappings) = prepared.candidate_mappings(edge) else {
            continue;
        };
        for mapping_index in candidate_mappings {
            let mapping = materialized
                .get(*mapping_index)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            let Some(boundary_owners) = prepared.boundaries_by_edge.get(mapping.brep_edge.0) else {
                continue;
            };
            let boundary_edge = topology
                .edges
                .get(mapping.brep_edge.0)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            for boundary in boundary_owners {
                let Some(record) = mapped_record(
                    edge,
                    mapping,
                    boundary_edge.parameter_range,
                    boundary.leaf_face,
                    options.geometric_tolerance,
                ) else {
                    continue;
                };
                if matches.iter().all(|existing: &CertifiedBoundaryReuse| {
                    existing.brep_edge != record.brep_edge
                        || !ranges_equal(existing.graph_subrange, record.graph_subrange)
                        || !ranges_equal(existing.brep_subrange, record.brep_subrange)
                }) {
                    matches.push(record);
                }
            }
        }
        let matches =
            normalize_certified_matches(topology, edge, matches, options.geometric_tolerance)?;
        if matches.is_empty() {
            continue;
        }
        for record in &matches {
            add_interior_cut(graph, edge.id, record.graph_subrange.0, &mut cuts);
            add_interior_cut(graph, edge.id, record.graph_subrange.1, &mut cuts);
        }
        records.extend(matches);
    }
    if cuts.iter().any(|edge_cuts| !edge_cuts.is_empty()) {
        return rebuild_graph(graph, &mut cuts)
            .map(BoundaryReuseResolution::RefinedGraph)
            .map(Some);
    }
    if records.is_empty() {
        return Ok(None);
    }
    if records.len() != chain.ordered_edges.len()
        || records
            .iter()
            .any(|record| record.leaf_face != records[0].leaf_face)
    {
        return Ok(Some(BoundaryReuseResolution::PartitionChain));
    }
    Ok(Some(BoundaryReuseResolution::Reused(records)))
}

fn mapping_key(
    parent: usize,
    strand: usize,
    first: IntersectionFaceRef,
    second: IntersectionFaceRef,
) -> MappingKey {
    let (first_kind, first_operand) = operand_key(first.operand);
    let (second_kind, second_operand) = operand_key(second.operand);
    (
        parent,
        strand,
        first_kind,
        first_operand,
        first.face_id.0,
        second_kind,
        second_operand,
        second.face_id.0,
    )
}

fn operand_key(operand: IntersectionOperand) -> (usize, usize) {
    match operand {
        IntersectionOperand::Target => (0, 0),
        IntersectionOperand::Tool(index) => (1, index),
    }
}

fn mapped_record(
    edge: &ExactIntersectionEdge,
    mapping: &MaterializedIntersectionEdge,
    boundary_range: (f32, f32),
    leaf_face: rcmg_topo::FaceId,
    tolerance: f32,
) -> Option<CertifiedBoundaryReuse> {
    let overlap = intersect_ranges(edge.parameter_range, mapping.graph_subrange)?;
    if (overlap.1 - overlap.0).abs() / (edge.parameter_range.1 - edge.parameter_range.0).abs()
        <= tolerance
        || (edge.curve.evaluate(overlap.1) - edge.curve.evaluate(overlap.0)).length()
            <= tolerance
    {
        return None;
    }
    let first = mapping.brep_parameter_from_graph(overlap.0)?;
    let second = mapping.brep_parameter_from_graph(overlap.1)?;
    if !contains(boundary_range, first) || !contains(boundary_range, second) {
        return None;
    }
    let brep_range = orient_range(first.min(second), first.max(second), boundary_range);
    if (brep_range.1 - brep_range.0).abs() / (boundary_range.1 - boundary_range.0).abs()
        <= tolerance
    {
        return None;
    }
    let reversed = (second - first).signum() != (brep_range.1 - brep_range.0).signum();
    Some(CertifiedBoundaryReuse::new(
        edge,
        overlap,
        mapping.brep_edge,
        brep_range,
        reversed,
        mapping.source_face,
        leaf_face,
    ))
}

fn intersect_ranges(first: (f32, f32), second: (f32, f32)) -> Option<(f32, f32)> {
    let low = first.0.min(first.1).max(second.0.min(second.1));
    let high = first.0.max(first.1).min(second.0.max(second.1));
    (high > low).then(|| orient_range(low, high, first))
}

fn orient_range(low: f32, high: f32, source: (f32, f32)) -> (f32, f32) {
    if source.1 >= source.0 {
        (low, high)
    } else {
        (high, low)
    }
}

fn contains(range: (f32, f32), parameter: f32) -> bool {
    parameter >= range.0.min(range.1) && parameter <= range.0.max(range.1)
}

fn ranges_equal(first: (f32, f32), second: (f32, f32)) -> bool {
    first.0 == second.0 && first.1 == second.1
}
