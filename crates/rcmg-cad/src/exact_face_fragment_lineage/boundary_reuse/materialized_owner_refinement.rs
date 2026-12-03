//! B-Rep 边局部切分前对既有交线映射所有者执行权威图细分。

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use rcmg_topo::BRepTopology;

use super::super::{
    CertifiedBoundaryReuse, FaceFragmentLineageError,
    boundary_partition::{add_interior_cut, rebuild_graph},
};
use crate::{
    ExactIntersectionGraph, MaterializedIntersectionEdge,
    exact_numeric_tolerance::accumulated_tolerance_budget,
};

/// 若局部 B-Rep 复用将破坏既有映射，先细分其权威图边并要求全事务重放。
pub(super) fn refine_materialized_owners(
    graph: &ExactIntersectionGraph,
    reused: &[CertifiedBoundaryReuse],
    materialized: &[MaterializedIntersectionEdge],
) -> Result<Option<ExactIntersectionGraph>, FaceFragmentLineageError> {
    let mut cuts = alloc::vec![Vec::<f32>::new(); graph.edges.len()];
    for record in reused {
        for mapping in materialized
            .iter()
            .filter(|mapping| mapping.brep_edge == record.brep_edge)
        {
            add_reuse_cuts(graph, mapping, record.brep_subrange, &mut cuts)?;
        }
    }
    if cuts.iter().all(Vec::is_empty) {
        return Ok(None);
    }
    rebuild_graph(graph, &mut cuts).map(Some)
}

/// 审计候选拓扑对历史物化边的修改，并把保留原 ID 的局部切分提升到权威图。
#[cfg(test)]
pub(crate) fn refine_stale_mappings(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    materialized: &[MaterializedIntersectionEdge],
) -> Result<Option<ExactIntersectionGraph>, FaceFragmentLineageError> {
    refine_selected_mappings(topology, graph, materialized.iter())
}

/// 仅审计已经被当前事务链消费的映射，计划映射仍保留给复用和切边迁移。
pub(crate) fn refine_active_mappings(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    materialized: &[MaterializedIntersectionEdge],
    active: &[bool],
) -> Result<Option<ExactIntersectionGraph>, FaceFragmentLineageError> {
    if materialized.len() != active.len() {
        trace_invalid_mapping_registry(materialized.len(), active.len());
        return Err(FaceFragmentLineageError::InvalidInput);
    }
    refine_selected_mappings(
        topology,
        graph,
        materialized
            .iter()
            .zip(active)
            .filter_map(|(mapping, active)| (*active).then_some(mapping)),
    )
}

fn refine_selected_mappings<'a>(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    materialized: impl IntoIterator<Item = &'a MaterializedIntersectionEdge>,
) -> Result<Option<ExactIntersectionGraph>, FaceFragmentLineageError> {
    let mut cuts = alloc::vec![Vec::<f32>::new(); graph.edges.len()];
    for mapping in materialized {
        let Some(edge) = topology.edges.get(mapping.brep_edge.0) else {
            trace_missing_mapping_owner(mapping, topology.edges.len());
            return Err(FaceFragmentLineageError::InvalidInput);
        };
        if ranges_equivalent(
            &edge.curve,
            edge.parameter_range,
            mapping.brep_subrange,
            graph.tolerance,
        ) {
            continue;
        }
        if !range_contains(
            &edge.curve,
            mapping.brep_subrange,
            edge.parameter_range,
            graph.tolerance,
        ) {
            trace_invalid_mapping_range(mapping, edge.parameter_range);
            return Err(FaceFragmentLineageError::InvalidInput);
        }
        add_reuse_cuts(graph, mapping, edge.parameter_range, &mut cuts)?;
    }
    if cuts.iter().all(Vec::is_empty) {
        return Ok(None);
    }
    rebuild_graph(graph, &mut cuts).map(Some)
}

fn add_reuse_cuts(
    graph: &ExactIntersectionGraph,
    mapping: &MaterializedIntersectionEdge,
    brep_subrange: (f32, f32),
    cuts: &mut [Vec<f32>],
) -> Result<(), FaceFragmentLineageError> {
    let edge = graph
        .edges
        .get(mapping.graph_edge.0)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    for brep_parameter in [brep_subrange.0, brep_subrange.1] {
        if !contains(mapping.brep_subrange, brep_parameter) {
            continue;
        }
        let graph_parameter = mapping
            .graph_parameter_from_brep(brep_parameter)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if !add_interior_cut(graph, mapping.graph_edge, graph_parameter, cuts) {
            continue;
        }
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!(
                "RCMG owner refinement cut: graph_edge={:?}, graph_range={:?}, mapped_brep={:?}, mapping_range={:?}, requested_range={brep_subrange:?}, cut={graph_parameter:?}",
                mapping.graph_edge,
                edge.parameter_range,
                mapping.brep_edge,
                mapping.brep_subrange,
            );
        }
    }
    Ok(())
}

fn contains(range: (f32, f32), parameter: f32) -> bool {
    parameter >= range.0.min(range.1) && parameter <= range.0.max(range.1)
}

fn ranges_equivalent(
    curve: &rcmg_topo::CurveGeometry,
    first: (f32, f32),
    second: (f32, f32),
    tolerance: f32,
) -> bool {
    range_contains(curve, first, second, tolerance)
        && range_contains(curve, second, first, tolerance)
}

fn range_contains(
    curve: &rcmg_topo::CurveGeometry,
    container: (f32, f32),
    requested: (f32, f32),
    tolerance: f32,
) -> bool {
    let low = container.0.min(container.1);
    let high = container.0.max(container.1);
    for parameter in [requested.0, requested.1] {
        let boundary = if parameter < low {
            Some(low)
        } else if parameter > high {
            Some(high)
        } else {
            None
        };
        let Some(boundary) = boundary else {
            continue;
        };
        if !parameter_roundoff_equivalent(parameter, boundary) {
            return false;
        }
        let requested_point = rcmg_topo::evaluate_curve(curve, parameter);
        let boundary_point = rcmg_topo::evaluate_curve(curve, boundary);
        let Some(budget) = accumulated_tolerance_budget(
            0.0,
            tolerance,
            requested_point,
            boundary_point,
        ) else {
            return false;
        };
        if (requested_point - boundary_point).length() > budget {
            return false;
        }
    }
    true
}

fn parameter_roundoff_equivalent(first: f32, second: f32) -> bool {
    if !first.is_finite() || !second.is_finite() {
        return false;
    }
    let scale = first.abs().max(second.abs()).max(1.0);
    (first - second).abs() <= f32::EPSILON * scale * 8.0
}

#[cfg(feature = "std")]
fn trace_invalid_mapping_registry(mapping_count: usize, active_count: usize) {
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG invalid active mapping registry: mappings={mapping_count}, active={active_count}"
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_invalid_mapping_registry(_mapping_count: usize, _active_count: usize) {}

#[cfg(feature = "std")]
fn trace_missing_mapping_owner(
    mapping: &MaterializedIntersectionEdge,
    topology_edge_count: usize,
) {
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG missing active mapping owner: mapping={mapping:?}, topology_edges={topology_edge_count}"
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_missing_mapping_owner(
    _mapping: &MaterializedIntersectionEdge,
    _topology_edge_count: usize,
) {
}

#[cfg(feature = "std")]
fn trace_invalid_mapping_range(
    mapping: &MaterializedIntersectionEdge,
    owner_range: (f32, f32),
) {
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG invalid active mapping range: graph_edge={:?}, brep_edge={:?}, mapped={:?}, owner={owner_range:?}, source_face={:?}, leaf_face={:?}, reversed={}",
            mapping.graph_edge,
            mapping.brep_edge,
            mapping.brep_subrange,
            mapping.source_face,
            mapping.leaf_face,
            mapping.reversed,
        );
    }
}

#[cfg(not(feature = "std"))]
fn trace_invalid_mapping_range(
    _mapping: &MaterializedIntersectionEdge,
    _owner_range: (f32, f32),
) {
}
