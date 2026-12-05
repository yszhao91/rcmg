//! 交线区间与既有叶子边界的双域认证、切边和无分裂复用。

extern crate alloc;

mod arrangement;
mod boundary_candidates;
mod boundary_tolerance;
mod certified_matches;
mod context;
mod curve_overlap;
pub(crate) use curve_overlap::{
    angular_overlap as native_angular_overlap, certify_circular_arc_overlap,
    certify_native_gap_mapping,
};
mod endpoint_tolerance;
mod mapped_reuse;
pub(crate) mod materialized_owner_refinement;
mod overlap_diagnostic;
mod parameter_correspondence;
mod parameter_overlap_certificate;
mod parameter_range;
mod partial_edge_split_plan;
mod polynomial_bezier_spans;
mod spatial_overlap_certificate;
mod spatial_parameter_overlap;
mod split_child;
mod unresolved_trace;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use arrangement::{
    BoundaryMatchScan, BoundarySnapshot, parent_parameter_range, scan_boundary_matches,
};
pub(crate) use arrangement::{
    OperandBoundaryOverlapArrangement, arrange_operand_boundary_overlaps,
    commit_prearranged_boundary_reuse,
};
pub(crate) use context::BoundaryReuseContext;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, ParametricCurve2D};

use super::{
    BoundaryIntersectionContext, BoundaryReuseResolution, CertifiedBoundaryReuse,
    FaceFragmentLineage, FaceFragmentLineageError,
    boundary_partition::{rebuild_graph, remap_parameter},
    boundary_reuse_split_diagnostic::diagnose_boundary_reuse_split,
};
use crate::exact_intersection_trim::FaceParameterization;
use crate::{
    ExactIntersectionGraph, FaceIntersectionChain, IntersectionEdgeId,
    IntersectionMaterializeOptions,
};
use curve_overlap::ParameterCurveOverlap;
use endpoint_tolerance::commit_reused_endpoint_tolerances as propagate_reused_endpoint_tolerances;
use overlap_diagnostic::spatial_overlap_certified;

const MAX_OVERLAP_DIAGNOSTIC_SAMPLES: usize = 64;

#[derive(Clone)]
pub(super) struct BoundaryOccurrence {
    leaf_face: FaceId,
    edge_id: EdgeId,
    curve: ParametricCurve2D,
    parameter_range: (f32, f32),
}

#[derive(Clone, Copy)]
pub(crate) struct BoundaryOwner {
    pub(crate) leaf_face: FaceId,
    pub(crate) edge_id: EdgeId,
}

#[cfg(test)]
pub(super) fn resolve_boundary_reuse(
    lineage: &FaceFragmentLineage,
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: FaceParameterization<'_>,
    materialized_edges: &mut [crate::MaterializedIntersectionEdge],
    options: IntersectionMaterializeOptions,
) -> Result<BoundaryReuseResolution, FaceFragmentLineageError> {
    let mut context = BoundaryReuseContext::new();
    resolve_boundary_reuse_cached(
        lineage,
        topology,
        graph,
        chain,
        surface,
        materialized_edges,
        options,
        &mut context,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_boundary_reuse_cached(
    lineage: &FaceFragmentLineage,
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    surface: FaceParameterization<'_>,
    materialized_edges: &mut [crate::MaterializedIntersectionEdge],
    options: IntersectionMaterializeOptions,
    context: &mut BoundaryReuseContext,
) -> Result<BoundaryReuseResolution, FaceFragmentLineageError> {
    let prepared = context.prepare(topology, lineage, materialized_edges)?;
    if let Some(resolution) = mapped_reuse::resolve_mapped_reuse(
        topology,
        graph,
        chain,
        prepared,
        materialized_edges,
        options,
    )? {
        return match resolution {
            BoundaryReuseResolution::Reused(records) => {
                if let Some(refined) = materialized_owner_refinement::refine_materialized_owners(
                    graph,
                    &records,
                    materialized_edges,
                )? {
                    #[cfg(feature = "std")]
                    if crate::exact_boolean_trace::enabled() {
                        eprintln!("RCMG boundary refinement source: mapped-reuse-owner");
                    }
                    Ok(BoundaryReuseResolution::RefinedGraph(refined))
                } else {
                    finalize_reused_edges(
                        topology,
                        graph,
                        records,
                        materialized_edges,
                        options.geometric_tolerance,
                    )
                }
            }
            other => Ok(other),
        };
    }
    let boundaries = leaf_boundaries(topology, lineage)?;
    let BoundaryMatchScan {
        mut graph_cuts,
        records,
        overlap_diagnostics,
        overlap_candidate_count,
    } = scan_boundary_matches(topology, graph, chain, surface, &boundaries, options)?;
    if graph_cuts.iter().any(|cuts| !cuts.is_empty()) {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!("RCMG boundary refinement source: graph-cuts");
        }
        return rebuild_graph(graph, &mut graph_cuts).map(BoundaryReuseResolution::RefinedGraph);
    }
    if records.is_empty() {
        unresolved_trace::trace_unresolved_boundary_chain(
            topology,
            graph,
            chain,
            &boundaries.occurrences,
        );
        return Ok(BoundaryReuseResolution::NoCertifiedOverlap(
            alloc::boxed::Box::new(super::WholeBoundaryOverlapDiagnostics {
                source_face: chain.face,
                candidate_count: overlap_candidate_count,
                candidates: overlap_diagnostics,
            }),
        ));
    }
    if records.len() != chain.ordered_edges.len()
        || records
            .iter()
            .any(|record| record.leaf_face != records[0].leaf_face)
    {
        return Ok(BoundaryReuseResolution::PartitionChain);
    }
    if let Some(refined) = materialized_owner_refinement::refine_materialized_owners(
        graph,
        &records,
        materialized_edges,
    )? {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!("RCMG boundary refinement source: certified-reuse-owner");
        }
        return Ok(BoundaryReuseResolution::RefinedGraph(refined));
    }
    finalize_reused_edges(
        topology,
        graph,
        records,
        materialized_edges,
        options.geometric_tolerance,
    )
}

/// 复用搜索只生成意图；切边、端点容差传播与失败回滚必须在同一事务中完成。
fn finalize_reused_edges(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    mut records: Vec<CertifiedBoundaryReuse>,
    materialized_edges: &mut [crate::MaterializedIntersectionEdge],
    tolerance: f32,
) -> Result<BoundaryReuseResolution, FaceFragmentLineageError> {
    commit_reuse_topology_transaction(
        topology,
        graph,
        &mut records,
        materialized_edges,
        tolerance,
    )?;
    Ok(BoundaryReuseResolution::Reused(records))
}

fn commit_reuse_topology_transaction(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    records: &mut [CertifiedBoundaryReuse],
    materialized_edges: &mut [crate::MaterializedIntersectionEdge],
    tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    let plans = partial_edge_split_plan::collect(topology, records, tolerance)
        .inspect_err(|e| trace_commit_failure("split-plan", e, records))?;
    if plans.is_empty() {
        return propagate_reused_endpoint_tolerances(topology, graph, records, tolerance)
            .inspect_err(|e| trace_commit_failure("endpoint-no-split", e, records));
    }
    let snapshot = topology.clone();
    if let Err(error) =
        apply_partial_brep_edge_splits(topology, records, materialized_edges, plans, tolerance)
    {
        trace_commit_failure("apply-split", &error, records);
        *topology = snapshot;
        return Err(error);
    }
    if let Err(error) = propagate_reused_endpoint_tolerances(topology, graph, records, tolerance) {
        trace_commit_failure("endpoint-after-split", &error, records);
        *topology = snapshot;
        return Err(error);
    }
    Ok(())
}

fn trace_commit_failure(
    stage: &str,
    error: &FaceFragmentLineageError,
    records: &[CertifiedBoundaryReuse],
) {
    #[cfg(feature = "std")]
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
        let ranges = records
            .iter()
            .take(8)
            .map(|r| (r.graph_edge, r.brep_edge, r.graph_subrange, r.brep_subrange))
            .collect::<Vec<_>>();
        eprintln!(
            "RCMG boundary commit failure: stage={stage}, error={error:?}, record_count={}, first_records={ranges:?}",
            records.len()
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (stage, error, records);
}

#[cfg(test)]
fn unique_match<T>(
    edge_id: IntersectionEdgeId,
    mut matches: Vec<T>,
) -> Result<Option<T>, FaceFragmentLineageError> {
    if matches.len() > 1 {
        return Err(FaceFragmentLineageError::AmbiguousBoundaryReuse(edge_id));
    }
    Ok(matches.pop())
}

fn leaf_boundaries(
    topology: &BRepTopology,
    lineage: &FaceFragmentLineage,
) -> Result<BoundarySnapshot, FaceFragmentLineageError> {
    let mut result = Vec::new();
    for face_id in lineage.descendants() {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let boundary_loop = topology
                .loops
                .get(loop_id.0)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            for (index, occurrence) in boundary_loop.edges.iter().enumerate() {
                let pcurve = topology.pcurve(*face_id, loop_id, index).ok_or(
                    FaceFragmentLineageError::MissingBoundaryPcurve(occurrence.edge_id),
                )?;
                result.push(BoundaryOccurrence {
                    leaf_face: *face_id,
                    edge_id: occurrence.edge_id,
                    curve: pcurve.curve.clone(),
                    parameter_range: pcurve.parameter_range,
                });
            }
        }
    }
    let candidates = boundary_candidates::BoundaryCandidateIndex::build(topology, &result);
    Ok(BoundarySnapshot {
        occurrences: result,
        candidates,
    })
}

/// 已物化映射只需要拓扑边所有者，不应为快速路径克隆全部 p-curve 或建立空间树。
pub(crate) fn leaf_boundary_owners(
    topology: &BRepTopology,
    lineage: &FaceFragmentLineage,
) -> Result<Vec<BoundaryOwner>, FaceFragmentLineageError> {
    let mut result = Vec::new();
    for face_id in lineage.descendants() {
        let face = topology
            .faces
            .get(face_id.0)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            let boundary_loop = topology
                .loops
                .get(loop_id.0)
                .ok_or(FaceFragmentLineageError::InvalidInput)?;
            result.extend(boundary_loop.edges.iter().map(|occurrence| BoundaryOwner {
                leaf_face: *face_id,
                edge_id: occurrence.edge_id,
            }));
        }
    }
    Ok(result)
}

fn certify_3d(
    topology: &BRepTopology,
    graph_edge: &crate::ExactIntersectionEdge,
    source_curve: &rcmg_topo::CurveGeometry,
    projected_range: (f32, f32),
    boundary: &BoundaryOccurrence,
    overlap: ParameterCurveOverlap,
    options: IntersectionMaterializeOptions,
) -> Result<bool, FaceFragmentLineageError> {
    let brep_edge = topology
        .edges
        .get(boundary.edge_id.0)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    if !spatial_overlap_certified(
        source_curve,
        overlap.first,
        &brep_edge.curve,
        overlap.second,
        overlap.reversed,
        options.geometric_tolerance,
    ) {
        return Ok(false);
    }
    for fraction in [0.0_f32, 0.5, 1.0] {
        let projected = lerp(overlap.first.0, overlap.first.1, fraction);
        let graph_parameter =
            remap_parameter(projected, projected_range, graph_edge.parameter_range);
        let graph_point = graph_edge.curve.evaluate(graph_parameter);
        let converted_point = rcmg_topo::evaluate_curve(source_curve, projected);
        if (graph_point - converted_point).length() > options.geometric_tolerance {
            return Ok(false);
        }
    }
    Ok(true)
}

fn add_graph_cut(
    graph: &ExactIntersectionGraph,
    edge_id: IntersectionEdgeId,
    parameter: f32,
    cuts: &mut [Vec<f32>],
) {
    super::boundary_partition::add_interior_cut(graph, edge_id, parameter, cuts);
}

fn apply_partial_brep_edge_splits(
    topology: &mut BRepTopology,
    records: &mut [CertifiedBoundaryReuse],
    materialized_edges: &mut [crate::MaterializedIntersectionEdge],
    plans: partial_edge_split_plan::Plans,
    tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    for (edge_id, points) in plans {
        let split =
            rcmg_topo::split_brep_edge(topology, edge_id, &points, tolerance).map_err(|error| {
                FaceFragmentLineageError::BoundaryReuseSplitDetailed(diagnose_boundary_reuse_split(
                    topology, edge_id, &points, records, tolerance, error,
                ))
            })?;
        remap_split_records(topology, records, edge_id, &split.edges, tolerance)?;
        remap_split_records(
            topology,
            materialized_edges,
            edge_id,
            &split.edges,
            tolerance,
        )?;
    }
    Ok(())
}

fn remap_split_records(
    topology: &BRepTopology,
    records: &mut [crate::MaterializedIntersectionEdge],
    split_edge: EdgeId,
    candidates: &[EdgeId],
    tolerance: f32,
) -> Result<(), FaceFragmentLineageError> {
    for record in records
        .iter_mut()
        .filter(|record| record.brep_edge == split_edge)
    {
        let resolution = split_child::resolve(
            topology,
            split_edge,
            record.brep_subrange,
            candidates,
            tolerance,
        )?;
        let child = resolution.edge_id();
        let range = resolution.remapped_range(
            record.brep_subrange,
            topology.edges[child.0].parameter_range,
        );
        if !record.retarget_brep_edge(child, range) {
            return Err(FaceFragmentLineageError::InvalidInput);
        }
    }
    Ok(())
}

fn lerp(start: f32, end: f32, fraction: f32) -> f32 {
    start + (end - start) * fraction
}
