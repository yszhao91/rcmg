//! 参数化闭合交线链的 B-Rep 实体化。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, EdgeOrientation, ExactParameterLoop, FaceSplitOccurrence, OrientedEdge,
    OrientedPCurveSegment, PCurveDomainError, PCurveDomainOptions,
};

use super::{
    IntersectionMaterializeError, IntersectionMaterializeOptions, MaterializedFaceSplit,
    validate_options,
};
use crate::{
    ExactIntersectionGraph, FaceIntersectionChain, IntersectionComponentKind,
    MaterializedIntersectionEdge, exact_intersection_curve_brep::brep_curve,
    exact_intersection_pcurve::projected_pcurve_parameterized,
    exact_intersection_trim::FaceParameterization,
};

pub(super) fn materialize_closed_face_chain_on_face(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    chain: &FaceIntersectionChain,
    target_face: rcmg_topo::FaceId,
    surface: FaceParameterization<'_>,
    captured_inner_loops: &[rcmg_topo::LoopId],
    options: IntersectionMaterializeOptions,
) -> Result<Option<MaterializedFaceSplit>, IntersectionMaterializeError> {
    validate_options(options)?;
    if chain.kind != IntersectionComponentKind::ClosedLoop || chain.ordered_edges.is_empty() {
        return Err(IntersectionMaterializeError::InvalidComponent);
    }
    let mut candidate = topology.clone();
    let mut occurrences = Vec::with_capacity(chain.ordered_edges.len());
    let mut mappings = Vec::with_capacity(chain.ordered_edges.len());
    for ordered_edge in &chain.ordered_edges {
        let graph_edge_id = ordered_edge.edge_id;
        let graph_edge = graph
            .edges
            .get(graph_edge_id.0)
            .ok_or(IntersectionMaterializeError::InvalidComponent)?;
        if graph_edge.first_face != chain.face && graph_edge.second_face != chain.face {
            return Err(IntersectionMaterializeError::FaceMismatch);
        }
        let (curve, range) = brep_curve(&graph_edge.curve, graph_edge.parameter_range)?;
        let start_node = graph
            .nodes
            .get(graph_edge.start.0)
            .ok_or(IntersectionMaterializeError::InvalidComponent)?;
        let end_node = graph
            .nodes
            .get(graph_edge.end.0)
            .ok_or(IntersectionMaterializeError::InvalidComponent)?;
        let start_vertex = vertex(
            &mut candidate,
            start_node.point,
            graph_edge.curve.evaluate(graph_edge.parameter_range.0),
            graph_edge.id,
            true,
            graph.tolerance,
            options.geometric_tolerance,
        )?;
        let end_vertex = vertex(
            &mut candidate,
            end_node.point,
            graph_edge.curve.evaluate(graph_edge.parameter_range.1),
            graph_edge.id,
            false,
            graph.tolerance,
            options.geometric_tolerance,
        )?;
        let edge_id = candidate.add_edge(start_vertex, end_vertex, curve, range);
        if start_vertex == end_vertex {
            let middle = rcmg_topo::evaluate_curve(
                &candidate.edges[edge_id.0].curve,
                (range.0 + range.1) * 0.5,
            );
            if (middle - start_node.point).length() > options.geometric_tolerance {
                candidate.edges[edge_id.0].degenerate = false;
            }
        }
        let pcurve = projected_pcurve_parameterized(
            &candidate.edges[edge_id.0].curve,
            range,
            surface,
            options,
        )?;
        occurrences.push(FaceSplitOccurrence {
            edge: if ordered_edge.forward {
                OrientedEdge::forward(edge_id)
            } else {
                OrientedEdge::reversed(edge_id)
            },
            pcurve,
            parameter_range: range,
        });
        mappings.push(MaterializedIntersectionEdge::new(
            graph_edge,
            graph_edge.parameter_range,
            edge_id,
            range,
            false,
            chain.face,
            target_face,
        ));
    }
    orient_separator(&mut occurrences);
    if !separator_has_resolved_area(&occurrences, options)? {
        return Ok(None);
    }
    let split = rcmg_topo::split_brep_face_by_closed_loop(
        &mut candidate,
        target_face,
        &occurrences,
        captured_inner_loops,
    )
    .map_err(|_| IntersectionMaterializeError::FaceSplit)?;
    *topology = candidate;
    Ok(Some(MaterializedFaceSplit {
        split,
        edges: mappings,
    }))
}

fn separator_has_resolved_area(
    occurrences: &[FaceSplitOccurrence],
    options: IntersectionMaterializeOptions,
) -> Result<bool, IntersectionMaterializeError> {
    let loop_item = ExactParameterLoop {
        segments: occurrences
            .iter()
            .map(|occurrence| OrientedPCurveSegment {
                curve: occurrence.pcurve.clone(),
                parameter_range: occurrence.parameter_range,
                reversed: occurrence.edge.orientation == EdgeOrientation::Reversed,
            })
            .collect(),
    };
    match loop_item.signed_area(PCurveDomainOptions {
        tolerance: options.parameter_tolerance,
        max_depth: options.max_depth,
    }) {
        Ok(area) => Ok(area.abs() > options.parameter_tolerance * options.parameter_tolerance),
        Err(PCurveDomainError::OpenLoop {
            previous_end_bits: None,
            next_start_bits: None,
            ..
        }) => Ok(false),
        Err(PCurveDomainError::SubdivisionLimit) => {
            Err(IntersectionMaterializeError::SubdivisionLimit)
        }
        Err(_) => Err(IntersectionMaterializeError::FaceSplit),
    }
}

fn orient_separator(occurrences: &mut [FaceSplitOccurrence]) {
    let mut points = Vec::new();
    for item in occurrences.iter() {
        let (start, end) = if item.edge.orientation == rcmg_topo::EdgeOrientation::Forward {
            item.parameter_range
        } else {
            (item.parameter_range.1, item.parameter_range.0)
        };
        for index in 0..8 {
            if let Ok(point) = item
                .pcurve
                .evaluate(start + (end - start) * index as f32 / 8.0)
            {
                points.push(point);
            }
        }
    }
    let area = (0..points.len())
        .map(|index| {
            let a = points[index];
            let b = points[(index + 1) % points.len()];
            a[0] as f64 * b[1] as f64 - a[1] as f64 * b[0] as f64
        })
        .sum::<f64>();
    // 环绕向属于底层曲面的参数域；FaceOrientation 只在三维有效边方向中组合一次。
    // inside 外环统一为正向，outside 孔环由 closed splitter 反向生成。
    if area < 0.0 {
        occurrences.reverse();
        for item in occurrences {
            item.edge = match item.edge.orientation {
                rcmg_topo::EdgeOrientation::Forward => OrientedEdge::reversed(item.edge.edge_id),
                rcmg_topo::EdgeOrientation::Reversed => OrientedEdge::forward(item.edge.edge_id),
            };
        }
    }
}

fn vertex(
    topology: &mut BRepTopology,
    node_point: XYZ<f32>,
    curve_point: XYZ<f32>,
    graph_edge: crate::IntersectionEdgeId,
    start: bool,
    graph_tolerance: f32,
    operation_tolerance: f32,
) -> Result<rcmg_topo::VertexId, IntersectionMaterializeError> {
    super::node_vertices::validate_tolerances(graph_tolerance, operation_tolerance)?;
    if let Some(index) = topology
        .vertices
        .iter()
        .position(|vertex| (vertex.point - node_point).length() <= operation_tolerance)
    {
        let id = topology.vertices[index].id;
        super::node_vertices::existing(
            topology,
            id,
            curve_point,
            graph_edge,
            start,
            operation_tolerance,
        )
    } else {
        super::node_vertices::fresh(
            topology,
            node_point,
            curve_point,
            graph_edge,
            start,
            graph_tolerance,
            operation_tolerance,
        )
    }
}

#[cfg(test)]
mod tests;
