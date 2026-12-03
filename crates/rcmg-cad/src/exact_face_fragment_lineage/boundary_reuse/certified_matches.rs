//! 已认证边界区间的确定性归并与真实歧义判定。

extern crate alloc;

mod endpoint;
use endpoint::snap_to_graph_endpoint;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, CurveGeometry};

use super::super::{CertifiedBoundaryReuse, FaceFragmentLineageError};
use crate::{ExactIntersectionEdge, exact_numeric_tolerance::accumulated_tolerance_budget};

/// 合并相邻叶子对同一拓扑边暴露的重复证书，并拒绝真正重叠的不同映射。
pub(super) fn normalize_certified_matches(
    topology: &BRepTopology,
    graph_edge: &ExactIntersectionEdge,
    mut matches: Vec<CertifiedBoundaryReuse>,
    tolerance: f32,
) -> Result<Vec<CertifiedBoundaryReuse>, FaceFragmentLineageError> {
    for candidate in &mut matches {
        candidate.graph_subrange.0 =
            snap_to_graph_endpoint(graph_edge, candidate.graph_subrange.0, tolerance);
        candidate.graph_subrange.1 =
            snap_to_graph_endpoint(graph_edge, candidate.graph_subrange.1, tolerance);
    }
    let mut nondegenerate = Vec::with_capacity(matches.len());
    for candidate in matches {
        if !interval_has_extent(graph_edge, candidate.graph_subrange, tolerance) {
            continue;
        }
        let boundary = topology
            .get_edge(candidate.brep_edge)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if curve_interval_has_extent(&boundary.curve, candidate.brep_subrange, tolerance) {
            nondegenerate.push(candidate);
        }
    }
    let mut matches = nondegenerate;
    matches.sort_by(|first, second| {
        normalized_range(first.graph_subrange)
            .0
            .total_cmp(&normalized_range(second.graph_subrange).0)
            .then_with(|| {
                normalized_range(first.graph_subrange)
                    .1
                    .total_cmp(&normalized_range(second.graph_subrange).1)
            })
            .then_with(|| first.brep_edge.0.cmp(&second.brep_edge.0))
            .then_with(|| first.leaf_face.0.cmp(&second.leaf_face.0))
    });
    let mut unique = Vec::<CertifiedBoundaryReuse>::new();
    'candidate: for candidate in matches {
        for existing in &mut unique {
            if equivalent_mapping(topology, graph_edge, existing, &candidate, tolerance)? {
                if candidate.leaf_face.0 < existing.leaf_face.0 {
                    *existing = candidate;
                }
                continue 'candidate;
            }
            if let Some(prefer_candidate) =
                certified_corner_duplicate(topology, graph_edge, existing, &candidate, tolerance)?
            {
                if prefer_candidate {
                    *existing = candidate;
                }
                continue 'candidate;
            }
            if intervals_overlap_with_extent(
                graph_edge,
                existing.graph_subrange,
                candidate.graph_subrange,
                tolerance,
            ) {
                return Err(FaceFragmentLineageError::AmbiguousBoundaryReuseDetailed {
                    graph_edge: graph_edge.id,
                    first_brep_edge: existing.brep_edge,
                    second_brep_edge: candidate.brep_edge,
                    first_leaf_face: existing.leaf_face,
                    second_leaf_face: candidate.leaf_face,
                    first_graph_range_bits: [
                        existing.graph_subrange.0.to_bits(),
                        existing.graph_subrange.1.to_bits(),
                    ],
                    second_graph_range_bits: [
                        candidate.graph_subrange.0.to_bits(),
                        candidate.graph_subrange.1.to_bits(),
                    ],
                });
            }
        }
        unique.push(candidate);
    }
    Ok(unique)
}

/// 相邻边在累计顶点证书内可能同时覆盖同一量化角点；这不是边界区间歧义。
fn certified_corner_duplicate(
    topology: &BRepTopology,
    graph_edge: &ExactIntersectionEdge,
    first: &CertifiedBoundaryReuse,
    second: &CertifiedBoundaryReuse,
    tolerance: f32,
) -> Result<Option<bool>, FaceFragmentLineageError> {
    let first_edge = topology
        .get_edge(first.brep_edge)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    let second_edge = topology
        .get_edge(second.brep_edge)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    let shared_vertices = [first_edge.start_vertex, first_edge.end_vertex]
        .into_iter()
        .filter(|vertex| *vertex == second_edge.start_vertex || *vertex == second_edge.end_vertex);
    for vertex_id in shared_vertices {
        let vertex = topology
            .get_vertex(vertex_id)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if !record_reaches_vertex(topology, first, vertex.point, vertex.tolerance, tolerance)?
            || !record_reaches_vertex(topology, second, vertex.point, vertex.tolerance, tolerance)?
        {
            continue;
        }
        let first_confined = graph_interval_inside_vertex_certificate(
            graph_edge,
            first.graph_subrange,
            vertex.point,
            vertex.tolerance,
            tolerance,
        )?;
        let second_confined = graph_interval_inside_vertex_certificate(
            graph_edge,
            second.graph_subrange,
            vertex.point,
            vertex.tolerance,
            tolerance,
        )?;
        if first_confined || second_confined {
            let prefer_second = match (first_confined, second_confined) {
                (true, false) => true,
                (false, true) => false,
                (true, true) => second.brep_edge.0 < first.brep_edge.0,
                (false, false) => unreachable!("分支已验证至少一个局部区间"),
            };
            return Ok(Some(prefer_second));
        }
    }
    Ok(None)
}

fn record_reaches_vertex(
    topology: &BRepTopology,
    record: &CertifiedBoundaryReuse,
    vertex_point: rcmg_core::XYZ<f32>,
    vertex_tolerance: f32,
    operation_tolerance: f32,
) -> Result<bool, FaceFragmentLineageError> {
    let edge = topology
        .get_edge(record.brep_edge)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    for parameter in [record.brep_subrange.0, record.brep_subrange.1] {
        let point = rcmg_topo::evaluate_curve(&edge.curve, parameter);
        let budget = accumulated_tolerance_budget(
            vertex_tolerance,
            operation_tolerance,
            vertex_point,
            point,
        )
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if (point - vertex_point).length() <= budget {
            return Ok(true);
        }
    }
    Ok(false)
}

fn graph_interval_inside_vertex_certificate(
    edge: &ExactIntersectionEdge,
    range: (f32, f32),
    vertex_point: rcmg_core::XYZ<f32>,
    vertex_tolerance: f32,
    operation_tolerance: f32,
) -> Result<bool, FaceFragmentLineageError> {
    for parameter in [range.0, (range.0 + range.1) * 0.5, range.1] {
        let point = edge.curve.evaluate(parameter);
        let budget = accumulated_tolerance_budget(
            vertex_tolerance,
            operation_tolerance,
            vertex_point,
            point,
        )
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if (point - vertex_point).length() > budget {
            return Ok(false);
        }
    }
    Ok(true)
}

fn interval_has_extent(edge: &ExactIntersectionEdge, range: (f32, f32), tolerance: f32) -> bool {
    let start = edge.curve.evaluate(range.0);
    let middle = edge.curve.evaluate((range.0 + range.1) * 0.5);
    let end = edge.curve.evaluate(range.1);
    (middle - start).length().max((end - middle).length()) > tolerance
}

fn curve_interval_has_extent(curve: &CurveGeometry, range: (f32, f32), tolerance: f32) -> bool {
    let start = rcmg_topo::evaluate_curve(curve, range.0);
    let middle = rcmg_topo::evaluate_curve(curve, (range.0 + range.1) * 0.5);
    let end = rcmg_topo::evaluate_curve(curve, range.1);
    (middle - start).length().max((end - middle).length()) > tolerance
}

fn equivalent_mapping(
    topology: &BRepTopology,
    graph_edge: &ExactIntersectionEdge,
    first: &CertifiedBoundaryReuse,
    second: &CertifiedBoundaryReuse,
    tolerance: f32,
) -> Result<bool, FaceFragmentLineageError> {
    if first.brep_edge != second.brep_edge {
        return Ok(false);
    }
    let boundary = topology
        .edges
        .get(first.brep_edge.0)
        .ok_or(FaceFragmentLineageError::InvalidInput)?;
    for fraction in [0.0_f32, 0.5, 1.0] {
        let first_graph = lerp(first.graph_subrange, fraction);
        let second_graph = lerp(second.graph_subrange, fraction);
        if (graph_edge.curve.evaluate(first_graph) - graph_edge.curve.evaluate(second_graph))
            .length()
            > tolerance
        {
            return Ok(false);
        }
        let first_boundary = first
            .brep_parameter_from_graph(first_graph)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        let second_boundary = second
            .brep_parameter_from_graph(second_graph)
            .ok_or(FaceFragmentLineageError::InvalidInput)?;
        if (rcmg_topo::evaluate_curve(&boundary.curve, first_boundary)
            - rcmg_topo::evaluate_curve(&boundary.curve, second_boundary))
        .length()
            > tolerance
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn intervals_overlap_with_extent(
    edge: &ExactIntersectionEdge,
    first: (f32, f32),
    second: (f32, f32),
    tolerance: f32,
) -> bool {
    let first = normalized_range(first);
    let second = normalized_range(second);
    let low = first.0.max(second.0);
    let high = first.1.min(second.1);
    if high <= low {
        return false;
    }
    interval_has_extent(edge, (low, high), tolerance)
}

fn normalized_range(range: (f32, f32)) -> (f32, f32) {
    (range.0.min(range.1), range.0.max(range.1))
}

fn lerp(range: (f32, f32), fraction: f32) -> f32 {
    range.0 + (range.1 - range.0) * fraction
}

#[cfg(test)]
mod measure_tests;
#[cfg(test)]
mod periodic_tests;
