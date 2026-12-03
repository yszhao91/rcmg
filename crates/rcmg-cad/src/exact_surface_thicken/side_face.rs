//! 面加厚侧壁及可精确降维的平移母线处理。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceId, OrientedEdge,
    ParametricCurve2D, SurfaceGeometry, VertexId,
};

use super::{ExactSurfaceThickenElement, ExactSurfaceThickenError, ExactSurfaceThickenProvenance};

mod surface;
use surface::side_surface;

pub(super) struct Request<'a> {
    pub(super) source_name: &'a str,
    pub(super) source_face: FaceId,
    pub(super) loop_index: usize,
    pub(super) edge_index: usize,
    pub(super) inner_use: &'a OrientedEdge,
    pub(super) outer_use: &'a OrientedEdge,
    pub(super) tolerance: f32,
}

pub(super) fn build(
    request: Request<'_>,
    topology: &mut BRepTopology,
    connectors: &mut BTreeMap<(usize, usize), EdgeId>,
    provenance: &mut Vec<ExactSurfaceThickenProvenance>,
) -> Result<FaceId, ExactSurfaceThickenError> {
    let Request {
        source_name,
        source_face,
        loop_index,
        edge_index,
        inner_use,
        outer_use,
        tolerance,
    } = request;
    let inner = topology
        .get_edge(inner_use.edge_id)
        .cloned()
        .ok_or(ExactSurfaceThickenError::MissingTopology)?;
    let outer = topology
        .get_edge(outer_use.edge_id)
        .cloned()
        .ok_or(ExactSurfaceThickenError::MissingTopology)?;
    let (inner_start, inner_end) = oriented_vertices(&inner, inner_use.orientation);
    let (outer_start, outer_end) = oriented_vertices(&outer, outer_use.orientation);
    let (end_connector, end_created) = connector(topology, connectors, inner_end, outer_end);
    let (start_connector, start_created) =
        connector(topology, connectors, inner_start, outer_start);
    for (edge, created, corner) in [
        (end_connector, end_created, "end"),
        (start_connector, start_created, "start"),
    ] {
        if created {
            provenance.push(ExactSurfaceThickenProvenance {
                source_name: format!(
                    "{source_name}/face/{}/connector/{loop_index}/{edge_index}/{corner}",
                    source_face.0,
                ),
                role: "thicken_connector".to_string(),
                element: ExactSurfaceThickenElement::Edge(edge),
            });
        }
    }
    let inner_reversed = inner_use.orientation == EdgeOrientation::Reversed;
    let outer_reversed = outer_use.orientation == EdgeOrientation::Reversed;
    if (inner.parameter_range.1 - inner.parameter_range.0).abs() <= f32::EPSILON
        || (outer.parameter_range.1 - outer.parameter_range.0).abs() <= f32::EPSILON
    {
        return Err(ExactSurfaceThickenError::DegenerateParameterRange);
    }
    let surface = side_surface(
        &inner.curve,
        inner.parameter_range,
        &outer.curve,
        outer.parameter_range,
        inner_reversed,
        outer_reversed,
        tolerance,
    );
    let face_id = FaceId(topology.faces.len());
    let loop_id = topology.add_loop(true);
    topology.loops[loop_id.0].add_edge(*inner_use);
    topology.loops[loop_id.0].add_edge(OrientedEdge::forward(end_connector));
    topology.loops[loop_id.0].add_edge(toggle(outer_use));
    topology.loops[loop_id.0].add_edge(OrientedEdge::reversed(start_connector));
    let (inner_pcurve, outer_pcurve, start_u, end_u) = match &surface {
        SurfaceGeometry::CurveExtrusion { .. } => (
            native_pcurve(0.0),
            native_pcurve(1.0),
            oriented_parameter(inner.parameter_range, inner_reversed, false),
            oriented_parameter(inner.parameter_range, inner_reversed, true),
        ),
        _ => (
            normalized_pcurve(inner.parameter_range, inner_reversed, 0.0),
            normalized_pcurve(outer.parameter_range, outer_reversed, 1.0),
            if inner_reversed { 1.0 } else { 0.0 },
            if inner_reversed { 0.0 } else { 1.0 },
        ),
    };
    let occurrences = [
        (inner_use.edge_id, inner_pcurve),
        (end_connector, connector_pcurve(end_u)),
        (outer_use.edge_id, outer_pcurve),
        (start_connector, connector_pcurve(start_u)),
    ];
    for (index, (edge_id, curve)) in occurrences.into_iter().enumerate() {
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index: index,
            edge_id,
            curve,
            parameter_range: topology.edges[edge_id.0].parameter_range,
        });
    }
    let face = topology.add_face(surface, loop_id);
    provenance.push(ExactSurfaceThickenProvenance {
        source_name: format!(
            "{source_name}/face/{}/side/{loop_index}/{edge_index}",
            source_face.0,
        ),
        role: "thicken_side_wall".to_string(),
        element: ExactSurfaceThickenElement::Face(face),
    });
    Ok(face)
}

fn native_pcurve(v: f32) -> ParametricCurve2D {
    ParametricCurve2D::Line {
        origin: [0.0, v],
        direction: [1.0, 0.0],
    }
}

fn connector_pcurve(u: f32) -> ParametricCurve2D {
    ParametricCurve2D::Line {
        origin: [u, 0.0],
        direction: [0.0, 1.0],
    }
}

fn oriented_parameter(range: (f32, f32), reversed: bool, end: bool) -> f32 {
    match (reversed, end) {
        (false, false) | (true, true) => range.0,
        (false, true) | (true, false) => range.1,
    }
}

fn connector(
    topology: &mut BRepTopology,
    connectors: &mut BTreeMap<(usize, usize), EdgeId>,
    inner: VertexId,
    outer: VertexId,
) -> (EdgeId, bool) {
    if let Some(edge) = connectors.get(&(inner.0, outer.0)) {
        return (*edge, false);
    }
    let start = topology.vertices[inner.0].point;
    let end = topology.vertices[outer.0].point;
    let edge = topology.add_edge(inner, outer, CurveGeometry::Line { start, end }, (0.0, 1.0));
    connectors.insert((inner.0, outer.0), edge);
    (edge, true)
}

fn oriented_vertices(
    edge: &rcmg_topo::BRepEdge,
    orientation: EdgeOrientation,
) -> (VertexId, VertexId) {
    match orientation {
        EdgeOrientation::Forward => (edge.start_vertex, edge.end_vertex),
        EdgeOrientation::Reversed => (edge.end_vertex, edge.start_vertex),
    }
}

fn normalized_pcurve(range: (f32, f32), reversed: bool, v: f32) -> ParametricCurve2D {
    let span = range.1 - range.0;
    if reversed {
        ParametricCurve2D::Line {
            origin: [range.1 / span, v],
            direction: [-1.0 / span, 0.0],
        }
    } else {
        ParametricCurve2D::Line {
            origin: [-range.0 / span, v],
            direction: [1.0 / span, 0.0],
        }
    }
}

fn toggle(edge: &OrientedEdge) -> OrientedEdge {
    match edge.orientation {
        EdgeOrientation::Forward => OrientedEdge::reversed(edge.edge_id),
        EdgeOrientation::Reversed => OrientedEdge::forward(edge.edge_id),
    }
}

#[cfg(test)]
#[path = "side_face/tests.rs"]
mod tests;
