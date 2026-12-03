//! 操作数边界重叠的跨链预排列与统一提交。

extern crate alloc;

mod scan;

use alloc::vec::Vec;
use rcmg_topo::BRepTopology;

use super::{
    BoundaryOccurrence, CertifiedBoundaryReuse, FaceFragmentLineage, FaceFragmentLineageError,
    add_graph_cut, boundary_candidates, commit_reuse_topology_transaction, leaf_boundaries,
    rebuild_graph,
};
use crate::{
    ExactIntersectionGraph, FaceIntersectionChain, IntersectionMaterializeOptions,
    exact_intersection_trim::FaceParameterization,
};
pub(super) use scan::{parent_parameter_range, scan_boundary_matches};
use scan::{
    parent_parameter_ranges, range_contains, scan_boundary_matches_with_parent_ranges,
};
pub(super) struct BoundarySnapshot {
    pub(super) occurrences: Vec<BoundaryOccurrence>,
    pub(super) candidates: boundary_candidates::BoundaryCandidateIndex,
}

pub(super) struct BoundaryMatchScan {
    pub(super) graph_cuts: Vec<Vec<f32>>,
    pub(super) records: Vec<CertifiedBoundaryReuse>,
    pub(super) overlap_diagnostics:
        Vec<super::super::WholeBoundaryOverlapCandidateDiagnostics>,
    pub(super) overlap_candidate_count: usize,
}

/// 不可变原始拓扑上的边界预排列结果。
pub(crate) enum OperandBoundaryOverlapArrangement {
    /// 当前图仍需统一细分，调用方必须让两个操作数共同重放。
    RefinedGraph(ExactIntersectionGraph),
    /// 图已稳定，同时保留全部双域认证映射供正式物化复用。
    Prepared(Vec<crate::MaterializedIntersectionEdge>),
}

/// 在权威图稳定后一次性提交预排列边界，避免正式物化阶段逐链重复切边和建索引。
pub(crate) fn commit_prearranged_boundary_reuse(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    records: &mut [crate::MaterializedIntersectionEdge],
    tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    if records.is_empty() {
        return Ok(());
    }
    let _trace = crate::exact_boolean_trace::stage("operand-prearranged-boundary-commit");
    commit_reuse_topology_transaction(topology, graph, records, &mut [], tolerance)
}

/// 在任何 B-Rep 拓扑切边前，以权威边界参数为公共坐标排布全部重合交线。
///
/// 输入交线图通常已经经过 arrangement，因此允许同一父边拥有多个子边。
/// 函数批量汇总每条链直接发现的切点，并把每个已认证区间的端点传播到共享
/// 同一条边界的其他图边，避免逐链固定点重放和数值级联。
pub(crate) fn arrange_operand_boundary_overlaps(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    chains: &[FaceIntersectionChain],
    options: IntersectionMaterializeOptions,
) -> Result<OperandBoundaryOverlapArrangement, FaceFragmentLineageError> {
    let _trace = crate::exact_boolean_trace::stage("operand-boundary-overlap-arrangement");
    let parent_ranges = parent_parameter_ranges(graph);
    let mut cuts = alloc::vec![Vec::<f32>::new(); graph.edges.len()];
    let mut records = Vec::new();
    let mut boundary_cache = (0..topology.faces.len())
        .map(|_| None)
        .collect::<Vec<Option<BoundarySnapshot>>>();
    for chain in chains {
        let Some(face) = topology.faces.get(chain.face.face_id.0) else {
            return Err(FaceFragmentLineageError::InvalidInput);
        };
        let Some(surface) = FaceParameterization::from_geometry(&face.surface) else {
            continue;
        };
        let Some(boundary_slot) = boundary_cache.get_mut(chain.face.face_id.0) else {
            return Err(FaceFragmentLineageError::InvalidInput);
        };
        if boundary_slot.is_none() {
            *boundary_slot = Some(
                leaf_boundaries(
                    topology,
                    &FaceFragmentLineage::new(chain.face),
                )
                .inspect_err(|error| {
                    trace_arrangement_chain_failure(chain, "leaf-boundaries", error);
                })?,
            );
        }
        let boundaries = boundary_slot
            .as_ref()
            .expect("刚初始化的面边界快照必须存在");
        let scan = scan_boundary_matches_with_parent_ranges(
            topology,
            graph,
            chain,
            surface,
            boundaries,
            &parent_ranges,
            options,
        )
        .inspect_err(|error| {
            trace_arrangement_chain_failure(chain, "scan-boundary-matches", error);
        })?;
        for (edge_cuts, discovered) in cuts.iter_mut().zip(scan.graph_cuts) {
            edge_cuts.extend(discovered);
        }
        records.extend(scan.records);
    }
    let mut authority_endpoints = (0..topology.edges.len())
        .map(|_| Vec::<f32>::new())
        .collect::<Vec<_>>();
    for record in &records {
        let Some(boundary) = topology.edges.get(record.brep_edge.0) else {
            trace_arrangement_record_failure(record, "missing-brep-edge", None);
            return Err(FaceFragmentLineageError::InvalidInput);
        };
        let Some(edge_endpoints) = authority_endpoints.get_mut(record.brep_edge.0) else {
            trace_arrangement_record_failure(record, "missing-endpoint-bucket", None);
            return Err(FaceFragmentLineageError::InvalidInput);
        };
        for parameter in [
            boundary.parameter_range.0,
            boundary.parameter_range.1,
            record.brep_subrange.0,
            record.brep_subrange.1,
        ] {
            if edge_endpoints
                .iter()
                .all(|existing| existing.to_bits() != parameter.to_bits())
            {
                edge_endpoints.push(parameter);
            }
        }
    }
    for source in &records {
        let Some(domain) = parent_ranges.get(source.graph_edge.0) else {
            trace_arrangement_record_failure(source, "missing-parent-domain", None);
            return Err(FaceFragmentLineageError::InvalidInput);
        };
        for graph_parameter in [domain.0, domain.1] {
            if !range_contains(source.graph_subrange, graph_parameter) {
                continue;
            }
            let Some(graph_edge) = graph.edges.get(source.graph_edge.0) else {
                trace_arrangement_record_failure(
                    source,
                    "missing-graph-edge",
                    Some(graph_parameter),
                );
                return Err(FaceFragmentLineageError::InvalidInput);
            };
            let graph_point = graph_edge.curve.evaluate(graph_parameter);
            let Ok(projection) = rcmg_topo::project_point_to_brep_edge(
                topology,
                source.brep_edge,
                graph_point,
                rcmg_topo::EdgeProjectionOptions {
                    geometric_tolerance: options.geometric_tolerance,
                    parameter_tolerance: options.parameter_tolerance,
                    ..rcmg_topo::EdgeProjectionOptions::default()
                },
            ) else {
                continue;
            };
            if projection.distance > options.geometric_tolerance {
                continue;
            }
            let boundary_parameter = projection.parameter;
            let Some(edge_endpoints) = authority_endpoints.get_mut(source.brep_edge.0) else {
                trace_arrangement_record_failure(source, "missing-endpoint-bucket", None);
                return Err(FaceFragmentLineageError::InvalidInput);
            };
            if edge_endpoints
                .iter()
                .all(|parameter| parameter.to_bits() != boundary_parameter.to_bits())
            {
                edge_endpoints.push(boundary_parameter);
            }
        }
    }
    for target in &records {
        let Some(edge_endpoints) = authority_endpoints.get(target.brep_edge.0) else {
            trace_arrangement_record_failure(target, "missing-endpoint-bucket", None);
            return Err(FaceFragmentLineageError::InvalidInput);
        };
        for boundary_parameter in edge_endpoints {
            if !range_contains(target.brep_subrange, *boundary_parameter) {
                continue;
            }
            let Some(graph_parameter) = target.graph_parameter_from_brep(*boundary_parameter) else {
                trace_arrangement_record_failure(
                    target,
                    "brep-to-graph-parameter",
                    Some(*boundary_parameter),
                );
                return Err(FaceFragmentLineageError::InvalidInput);
            };
            add_graph_cut(graph, target.graph_edge, graph_parameter, &mut cuts);
        }
    }
    if cuts.iter().all(Vec::is_empty) {
        return Ok(OperandBoundaryOverlapArrangement::Prepared(records));
    }
    rebuild_graph(graph, &mut cuts).map(OperandBoundaryOverlapArrangement::RefinedGraph)
}

#[cfg(feature = "std")]
fn trace_arrangement_chain_failure(
    chain: &FaceIntersectionChain,
    stage: &str,
    error: &FaceFragmentLineageError,
) {
    if !crate::exact_boolean_trace::enabled() {
        return;
    }
    eprintln!(
        "RCMG boundary arrangement chain failure: face={:?}, kind={:?}, stage={stage}, edge_count={}, first_edge={:?}, last_edge={:?}, error={error:?}",
        chain.face,
        chain.kind,
        chain.ordered_edges.len(),
        chain.ordered_edges.first().map(|edge| edge.edge_id),
        chain.ordered_edges.last().map(|edge| edge.edge_id),
    );
}

#[cfg(feature = "std")]
fn trace_arrangement_record_failure(
    record: &CertifiedBoundaryReuse,
    stage: &str,
    parameter: Option<f32>,
) {
    if !crate::exact_boolean_trace::enabled() {
        return;
    }
    eprintln!(
        "RCMG boundary arrangement record failure: stage={stage}, graph_edge={:?}, brep_edge={:?}, parent={:?}, strand={:?}, graph_range={:?}, brep_range={:?}, parameter={parameter:?}",
        record.graph_edge,
        record.brep_edge,
        record.parent_edge,
        record.strand_id,
        record.graph_subrange,
        record.brep_subrange,
    );
}

#[cfg(not(feature = "std"))]
fn trace_arrangement_chain_failure(
    _chain: &FaceIntersectionChain,
    _stage: &str,
    _error: &FaceFragmentLineageError,
) {
}

#[cfg(not(feature = "std"))]
fn trace_arrangement_record_failure(
    _record: &CertifiedBoundaryReuse,
    _stage: &str,
    _parameter: Option<f32>,
) {
}
