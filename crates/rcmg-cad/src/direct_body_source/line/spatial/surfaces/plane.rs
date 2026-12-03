//! 空间直段与真实Plane的唯一端点接触；不把面上原点授权为整段共面。
use super::super::*;
use rcmg_geometry::plane_frame_relation::point_on_plane_support_f32;
use rcmg_surface::PlaneSurface;

pub(super) fn certify(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    endpoints: &mut Endpoints,
    id: FaceId,
    plane: PlaneSurface<f32>,
) -> Result<(), Error> {
    let frame = [plane.origin, plane.u_axis, plane.v_axis];
    let [first, last] = endpoints
        .points
        .map(|p| point_on_plane_support_f32(frame, p).map_err(|_| Error::UncertifiedPlaneGroup));
    let side = match (first?, last?) {
        (true, false) => 0,
        (false, true) => 1,
        // 两端离面不证明无内部穿越；两端在面属于旧Planar能力，不借此分支放行。
        _ => return Err(Error::UnsupportedIntersection),
    };
    let hint = match endpoints.native[side] {
        Some(NativePoint::Face(face, uv)) if face == id => Some(uv),
        // 原同Key Vertex可在多个Plane上分别核参数；不是任取首Face或借外源ID。
        _ if endpoints.vertices[side].is_some() => None,
        _ => return Err(Error::UnsupportedIntersection),
    };
    super::super::face_point::prepare(
        source,
        decoded,
        &mut endpoints.domains,
        id,
        endpoints.points[side],
        hint,
    )?
    .ok_or(Error::UnsupportedIntersection)?;
    // 严格Plane支撑已证恰一端on、另一端off；仿射整段唯一交点就是该已认证端口。
    // Face没有分区、root线保持真实XYZ，调用方仍逐一审查全部其它Face。
    Ok(())
}
#[cfg(test)]
mod tests;
