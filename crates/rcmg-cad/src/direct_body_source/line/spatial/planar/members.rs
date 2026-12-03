//! 本工作Plane成员只投影原Face/native关联及严格支撑；其它空间旧几何不交给二维核猜。
use super::super::*;
use alloc::collections::BTreeSet;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepEdge, CurveGeometry, EdgeId, FaceId, SurfaceGeometry};

pub(super) struct Members {
    pub edges: BTreeSet<EdgeId>,
    pub vertices: BTreeSet<VertexId>,
    pub faces: BTreeSet<FaceId>,
}
pub(super) fn collect(
    decoded: &DecodedDirectBody,
    plane: PlaneSurface<f32>,
) -> Result<Members, Error> {
    let t = &decoded.topology;
    let mut result = Members {
        edges: BTreeSet::new(),
        vertices: BTreeSet::new(),
        faces: BTreeSet::new(),
    };
    for face in &t.faces {
        if let SurfaceGeometry::Plane(other) = face.surface
            && super::super::native_uv::same_support(plane, other)?
        {
            result.faces.insert(face.id);
            for ring in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
                result
                    .edges
                    .extend(t.loops[ring.0].edges.iter().map(|e| e.edge_id));
            }
        }
    }
    let direct = crate::direct_body_source::DirectBodyPlane {
        origin: xyz(plane.origin),
        u_axis: xyz(plane.u_axis),
        v_axis: xyz(plane.v_axis),
    };
    if let Some(handle) = decoded.native_parameters.plane_index(direct) {
        result.edges.extend(
            decoded
                .native_parameters
                .edges_on_plane(handle)
                .map(|(id, _)| id),
        );
    }
    let frame = [plane.origin, plane.u_axis, plane.v_axis];
    for edge in &t.edges {
        let member = match edge.curve {
            CurveGeometry::Line { start, end } => {
                let a =
                    rcmg_geometry::plane_frame_relation::point_on_plane_support_f32(frame, start)
                        .map_err(|_| Error::UncertifiedPlaneGroup)?;
                let b = rcmg_geometry::plane_frame_relation::point_on_plane_support_f32(frame, end)
                    .map_err(|_| Error::UncertifiedPlaneGroup)?;
                a && b
            }
            CurveGeometry::CircularArc {
                center,
                normal,
                reference_direction,
                ..
            } => {
                let (x, y) =
                    rcmg_topo::tessellation::circular_arc_axes(normal, reference_direction);
                super::super::native_uv::same_support(
                    plane,
                    PlaneSurface {
                        origin: center,
                        u_axis: x,
                        v_axis: y,
                    },
                )?
            }
            _ => false,
        };
        if member {
            result.edges.insert(edge.id);
        }
    }
    for id in &result.edges {
        let e = &t.edges[id.0];
        result.vertices.extend([e.start_vertex, e.end_vertex]);
    }
    Ok(result)
}
/// 原carrier/native trim的真实端点恰可表示为stored点时，才授三维有限f32适配。
/// 只借原numeric仿射证书，不把point(round(t))相等冒充真实native等式。
pub(super) fn segment(t: &rcmg_topo::BRepTopology, e: &BRepEdge) -> Option<[XYZ<f32>; 2]> {
    let CurveGeometry::Line { start, end } = e.curve else {
        return None;
    };
    let points = [
        t.vertices[e.start_vertex.0].point,
        t.vertices[e.end_vertex.0].point,
    ];
    for (t, p) in [e.parameter_range.0, e.parameter_range.1]
        .into_iter()
        .zip(points)
    {
        for ((a, b), p) in xyz(start).into_iter().zip(xyz(end)).zip(xyz(p)) {
            if !crate::direct_body_source::planar_lines::numeric::affine(a, b, t, p) {
                return None;
            }
        }
    }
    Some(points)
}
pub(super) fn covered(
    decoded: &DecodedDirectBody,
    members: &Members,
    points: [XYZ<f32>; 2],
) -> Result<Option<EdgeId>, Error> {
    use rcmg_geometry::line_incidence::{
        LineIncidence3DExact, certify_line_incidence_3d_exact_f32,
    };
    for id in &members.edges {
        let Some(old) = segment(&decoded.topology, &decoded.topology.edges[id.0]) else {
            continue;
        };
        if let LineIncidence3DExact::Overlap(overlap) =
            certify_line_incidence_3d_exact_f32(points.map(xyz), old.map(xyz))
                .map_err(|_| Error::UncertifiedJunction)?
        {
            let [first, last] = overlap.into_ends();
            let [a, _] = first.into_parameters();
            let [b, _] = last.into_parameters();
            if a.compare_endpoint(false) == core::cmp::Ordering::Equal
                && b.compare_endpoint(true) == core::cmp::Ordering::Equal
            {
                return Ok(Some(*id));
            }
        }
    }
    Ok(None)
}
// 只读原Face Loop出现关系；共享边和端点接触资格消费同一投影。
pub(super) fn owns(decoded: &DecodedDirectBody, face: FaceId, edge: EdgeId) -> bool {
    let face = &decoded.topology.faces[face.0];
    core::iter::once(face.outer_loop)
        .chain(face.inner_loops.iter().copied())
        .any(|id| {
            decoded.topology.loops[id.0]
                .edges
                .iter()
                .any(|e| e.edge_id == edge)
        })
}
fn xyz(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
