//! 非工作Plane若仅在本笔端点接触同一member边，原二维Split覆盖其全部Face使用。
use super::{
    super::*,
    members::{self, Members},
};
use rcmg_geometry::{
    line_incidence::{LineIncidence3DExact, certify_line_incidence_3d_exact_f32},
    plane_frame_relation::point_on_plane_support_f32,
};
use rcmg_topo::SurfaceGeometry;

/// 调用方须先证新段真实Frame表达式恰等此f32段；不以RN点替真实native域。
pub(super) fn endpoint_only(
    decoded: &DecodedDirectBody,
    face: FaceId,
    group: &Members,
    points: [XYZ<f32>; 2],
) -> Result<bool, Error> {
    let SurfaceGeometry::Plane(plane) = decoded.topology.faces[face.0].surface else {
        return Ok(false);
    };
    let frame = [plane.origin, plane.u_axis, plane.v_axis];
    let [a, b] = points
        .map(|p| point_on_plane_support_f32(frame, p).map_err(|_| Error::UncertifiedPlaneGroup));
    let [a, b] = [a?, b?];
    if a == b {
        return Ok(false);
    }
    // Plane是仿射：恰一端在面上、另端严格不在，整段的唯一支撑交点必是该端。
    let end = b;
    for edge in &group.edges {
        if !members::owns(decoded, face, *edge) {
            continue;
        }
        let Some(old) = members::segment(&decoded.topology, &decoded.topology.edges[edge.0]) else {
            continue;
        };
        let relation = certify_line_incidence_3d_exact_f32(points.map(xyz), old.map(xyz))
            .map_err(|_| Error::UncertifiedJunction)?;
        if let LineIncidence3DExact::Point(point) = relation {
            let actual = point
                .round_point()
                .map_err(|_| Error::UncertifiedJunction)?;
            let [parameter, _] = point.into_parameters();
            if parameter.compare_endpoint(end) == core::cmp::Ordering::Equal
                && actual == xyz(points[usize::from(end)])
            {
                // 来源是此Face真正使用的原member Edge；不是Face内部近点/坐标焊接。
                return Ok(true);
            }
        }
    }
    Ok(false)
}
fn xyz(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
#[cfg(test)]
mod tests;
