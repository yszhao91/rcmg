//! 直段和切角为真实平面。部分旋转仅保留非零轨道，轴点允许多组 UV 对应同一 XYZ。
use super::*;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepPCurve, ParametricCurve2D};

pub(super) fn create(
    top: &mut BRepTopology,
    start: EdgeId,
    end: EdgeId,
    rails: [Option<EdgeId>; 2],
    orbit: Option<plan::Orbit>,
    tol: f32,
) -> ResultOf<FaceId> {
    let loop_id = top.add_loop(true);
    let ordered = [
        Some(OrientedEdge::forward(start)),
        rails[1].map(OrientedEdge::forward),
        Some(OrientedEdge::reversed(end)),
        rails[0].map(OrientedEdge::reversed),
    ];
    for edge in ordered.into_iter().flatten() {
        top.loops[loop_id.0].add_edge(edge);
    }
    if let Some(o) = orbit {
        let angle = o.angle as f32;
        let face = top.add_face(
            SurfaceGeometry::CurveRevolution {
                profile: top.edges[start.0].curve.clone(),
                profile_parameter_range: (0., 1.),
                axis_origin: narrow(o.origin, tol.into())?,
                axis_direction: narrow(o.axis, 1e-6)?.normalize(),
                start_angle: 0.,
                end_angle: angle,
            },
            loop_id,
        );
        let corners = [[0., 0.], [1., 0.], [1., angle], [0., angle]];
        if rails.iter().all(Option::is_some) {
            crate::populate_rectangular_face_pcurves(top, face, loop_id, corners)
                .map_err(|_| "旋转面参数曲线失败")?;
        } else {
            let mut edge_index = 0;
            for (slot, item) in ordered.iter().enumerate() {
                if let Some(occ) = item {
                    let edge_id = occ.edge_id;
                    let (origin, direction) = match slot {
                        0 => ([0., 0.], [1., 0.]),
                        1 => ([1., 0.], [0., 1.]),
                        2 => ([0., angle], [1., 0.]),
                        _ => ([0., 0.], [0., 1.]),
                    };
                    top.add_pcurve(BRepPCurve {
                        face_id: face,
                        loop_id,
                        edge_index,
                        edge_id,
                        curve: ParametricCurve2D::Line { origin, direction },
                        parameter_range: top.edges[edge_id.0].parameter_range,
                    });
                    edge_index += 1;
                }
            }
        }
        return Ok(face);
    }
    let point = |id: VertexId| top.vertices[id.0].point;
    let base = &top.edges[start.0];
    let origin = point(base.start_vertex);
    let u = (point(base.end_vertex) - origin).normalize();
    let rail = &top.edges[rails[0].or(rails[1]).ok_or("无有效侧边")?.0];
    let d = point(rail.end_vertex) - point(rail.start_vertex);
    let v = (d - u * u.dot(d)).normalize();
    if !v.length().is_finite() || v.length() < 0.99 {
        return Err("平面转接退化");
    }
    let face = top.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(origin, u, v)),
        loop_id,
    );
    crate::populate_planar_face_pcurves(top, face, origin, u, v, tol)
        .map_err(|_| "直段或切角参数曲线失败")?;
    Ok(face)
}
