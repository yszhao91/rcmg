//! 唯一原面域/精确中点见证；边界只凭已核证的原边关联准入。
use super::*;
use crate::constraints::ParametricCurve;
use rcmg_topo::planar_arrangement::{PlanarArrangementCurve, PlanarHalfEdge};

pub(super) fn on_loop(
    graph: &PlanarArrangement<usize>,
    node: usize,
    edges: &[rcmg_topo::OrientedEdge],
) -> bool {
    graph.nodes[node].outgoing.iter().any(|at| {
        edges
            .iter()
            .any(|edge| edge.edge_id.0 == graph.half_edges[*at].source_id)
    })
}

pub(super) fn endpoint_allowed(
    prepared: &Prepared,
    patch: &PlanarFacePatch,
    graph: &PlanarArrangement<usize>,
    node: usize,
) -> Result<bool, Error> {
    if patch
        .strict_face_at(graph.nodes[node].point)
        .map_err(Error::PlanarPatch)?
        .is_some()
    {
        return Ok(true);
    }
    let topology = &prepared.decoded.topology;
    let mut supported = false;
    for &at in &graph.nodes[node].outgoing {
        let edge = EdgeId(graph.half_edges[at].source_id);
        if patch.edges().binary_search(&edge).is_err() {
            continue;
        }
        if patch.boundary_edges().binary_search(&edge).is_err() {
            supported = true;
            continue;
        }
        // 真实孔边界仍拒绝；被另一原Face填满的内部共享环不在boundary_edges中。
        for &face in patch.faces() {
            let item = &topology.faces[face.0];
            if item
                .inner_loops
                .iter()
                .any(|id| topology.loops[id.0].edges.iter().any(|e| e.edge_id == edge))
            {
                return Ok(false);
            }
            supported |= topology.loops[item.outer_loop.0]
                .edges
                .iter()
                .any(|e| e.edge_id == edge);
        }
    }
    Ok(supported)
}

pub(super) fn span_face(
    prepared: &Prepared,
    patch: &PlanarFacePatch,
    half: &PlanarHalfEdge<usize>,
    curve: &ParametricCurve,
    tolerance: f32,
) -> Result<FaceId, Error> {
    let alpha = (half.parameter_start + half.parameter_end) * 0.5;
    let midpoint = curve.point(alpha);
    let world = if half.source_id == prepared.decoded.topology.edges.len() {
        prepared.points
    } else {
        let edge = &prepared.decoded.topology.edges[half.source_id];
        [
            prepared.decoded.topology.vertices[edge.start_vertex.0].point,
            prepared.decoded.topology.vertices[edge.end_vertex.0].point,
        ]
    };
    let exact = rcmg_geometry::point_distance::line_point_interval_f32(
        world[0],
        world[1],
        junctions::points::scalar(alpha),
    )
    .map_err(|_| Error::UncertifiedJunction)?;
    let represented = prepared.plane.origin
        + prepared.plane.u_axis * midpoint[0]
        + prepared.plane.v_axis * midpoint[1];
    junctions::points::within(exact, represented, tolerance)?;
    let crate::constraints::ParametricCurve::Line { start, end } = curve else {
        return Err(Error::UnsupportedIntersection);
    };
    let uv_interval = rcmg_geometry::point_distance::line_point_interval_f32(
        *start,
        *end,
        junctions::points::scalar(alpha),
    )
    .map_err(|_| Error::UncertifiedJunction)?;
    junctions::points::within(
        uv_interval,
        rcmg_core::XYZ::new(midpoint[0], midpoint[1], 0.),
        prepared.parameter_tolerance,
    )?;
    patch
        .strict_face_at(midpoint)
        .map_err(Error::PlanarPatch)?
        .ok_or_else(|| SourceError::BoundaryCrossing.into())
}
