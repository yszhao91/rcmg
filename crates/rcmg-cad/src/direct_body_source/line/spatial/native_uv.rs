//! 原native点见证向唯一工作Frame投影；不以world逆投影替代原V4/Edge t/Face UV。
use super::*;
use crate::exact_planar_pcurve::PlanarCoordinates;
use rcmg_surface::PlaneSurface;
use rcmg_topo::SurfaceGeometry;

pub(super) fn on_declared_plane(
    decoded: &DecodedDirectBody,
    endpoints: &Endpoints,
    handle: usize,
    side: usize,
) -> Result<Option<[f32; 2]>, Error> {
    if let Some(vertex) = endpoints.vertices[side]
        && let Some(uv) = decoded.native_parameters.vertex_uv(handle, vertex)
    {
        return Ok(Some(uv));
    }
    if let Some(NativePoint::Edge(edge, t)) = endpoints.native[side] {
        return decoded
            .native_parameters
            .edge_curve(handle, edge)
            .map(|curve| curve.evaluate(t).map_err(|_| Error::UncertifiedJunction))
            .transpose();
    }
    Ok(None)
}
/// 每端分别消费同一Frame的原Vertex/Edge/Face见证，允许真实混合来源。
/// 这里只选原Plane；参数残差、全Source影响和编辑图仍由原后续Owner完整审核。
pub(super) fn on_plane(
    decoded: &DecodedDirectBody,
    endpoints: &Endpoints,
    plane: PlaneSurface<f32>,
    tolerance: f32,
) -> Result<bool, Error> {
    let coordinates = PlanarCoordinates::try_new(plane, tolerance)
        .map_err(crate::direct_body_source::DirectBodySourceError::PlanarCoordinates)?;
    for side in 0..2 {
        if point(decoded, endpoints, plane, &coordinates, side)?.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(super) fn point(
    decoded: &DecodedDirectBody,
    endpoints: &Endpoints,
    plane: PlaneSurface<f32>,
    coordinates: &PlanarCoordinates,
    side: usize,
) -> Result<Option<[f32; 2]>, Error> {
    let p = crate::direct_body_source::DirectBodyPlane {
        origin: xyz(plane.origin),
        u_axis: xyz(plane.u_axis),
        v_axis: xyz(plane.v_axis),
    };
    if let Some(handle) = decoded.native_parameters.plane_index(p)
        && let Some(uv) = on_declared_plane(decoded, endpoints, handle, side)?
    {
        return Ok(Some(uv));
    }
    match endpoints.native[side] {
        Some(NativePoint::Face(face, uv)) => {
            let SurfaceGeometry::Plane(other) = decoded.topology.faces[face.0].surface else {
                return Ok(None);
            };
            if !same_support(plane, other)? {
                return Ok(None);
            }
            Ok(Some(
                coordinates
                    .frame_map(other)
                    .and_then(|map| map.point(uv))
                    .map_err(crate::direct_body_source::DirectBodySourceError::PlanarCoordinates)?,
            ))
        }
        Some(NativePoint::Edge(edge, t)) => {
            let mut result = None;
            for pcurve in decoded
                .topology
                .pcurves
                .iter()
                .filter(|p| p.edge_id == edge)
            {
                let SurfaceGeometry::Plane(other) =
                    decoded.topology.faces[pcurve.face_id.0].surface
                else {
                    continue;
                };
                if !same_support(plane, other)? {
                    continue;
                }
                let uv = pcurve
                    .curve
                    .evaluate(t)
                    .map_err(|_| Error::UncertifiedJunction)?;
                let uv = coordinates
                    .frame_map(other)
                    .and_then(|map| map.point(uv))
                    .map_err(crate::direct_body_source::DirectBodySourceError::PlanarCoordinates)?;
                if result.is_some_and(|old| old != uv) {
                    return Err(Error::UncertifiedJunction);
                }
                result = Some(uv);
            }
            Ok(result)
        }
        None => Ok(None),
    }
}
pub(super) fn same_support(a: PlaneSurface<f32>, b: PlaneSurface<f32>) -> Result<bool, Error> {
    use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32 as relation;
    let a = [a.origin, a.u_axis, a.v_axis];
    Ok(
        relation(a, [b.origin, b.u_axis, b.v_axis]).map_err(|_| Error::UncertifiedPlaneGroup)?
            || relation(a, [b.origin, b.u_axis, -b.v_axis])
                .map_err(|_| Error::UncertifiedPlaneGroup)?,
    )
}
fn xyz(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}

#[cfg(test)]
mod tests;
