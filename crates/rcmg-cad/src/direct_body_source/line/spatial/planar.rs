//! 三维输入仅在真实共同Plane已证时投影UV；继续消费原Face/Root算法和身份，不造占位面。
use super::*;
mod cap;
mod contact;
mod guard;
mod members;
#[cfg(test)]
mod tests;
use crate::direct_body_source::{DirectBodyPlane, DirectBodyRootLineRequest};
use crate::exact_planar_pcurve::PlanarCoordinates;
use rcmg_geometry::plane_frame_relation::{
    point_on_plane_support_f32, same_oriented_plane_support_f32,
};
use rcmg_geometry::{PredicateSign, orient2d_sign};
use rcmg_surface::PlaneSurface;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

pub(super) fn apply(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    endpoints: &Endpoints,
    budget: Budget,
    allocator: &mut impl FnMut() -> String,
) -> Result<Option<DirectBodyLineEditResult>, Error> {
    let mut selected: Option<(PlaneSurface<f32>, Option<usize>)> = None;
    let mut ambiguous = false;
    for (at, face) in decoded.topology.faces.iter().enumerate() {
        if let SurfaceGeometry::Plane(plane) = face.surface
            && (contains(plane, endpoints.points)?
                || super::native_uv::on_plane(decoded, endpoints, plane, source.tolerance)?)
        {
            select(&mut selected, plane, Some(at), &mut ambiguous)?;
        }
    }
    for support in source.plane_supports.iter().flatten() {
        let plane = surface(support.plane);
        if contains(plane, endpoints.points)?
            || super::native_uv::on_plane(decoded, endpoints, plane, source.tolerance)?
        {
            select(&mut selected, plane, None, &mut ambiguous)?;
        }
    }
    // 没有持久Plane时，须已有真实Line和非共线第三点确定唯一坐标Plane。
    // 单条Line不选任意Plane、不写影子Frame；只有真实共面闭圈工作才借此投影。
    if selected.is_none()
        && !decoded.topology.edges.is_empty()
        && decoded.topology.faces.is_empty()
        && decoded
            .topology
            .edges
            .iter()
            .all(|e| matches!(e.curve, CurveGeometry::Line { .. }))
    {
        let point = endpoints.points[0];
        for axis in 0..3 {
            let coordinates = |p: XYZ<f32>| [p.x, p.y, p.z];
            let value = coordinates(point)[axis];
            if endpoints
                .points
                .iter()
                .chain(decoded.topology.vertices.iter().map(|v| &v.point))
                .all(|p| coordinates(*p)[axis] == value)
            {
                let axes = [(axis + 1) % 3, (axis + 2) % 3];
                let projected = |p: XYZ<f32>| axes.map(|a| f64::from(coordinates(p)[a]));
                let mut noncollinear = false;
                for old in &decoded.topology.vertices {
                    noncollinear |= orient2d_sign(
                        projected(endpoints.points[0]),
                        projected(endpoints.points[1]),
                        projected(old.point),
                    )
                    .map_err(|_| Error::UncertifiedPlaneGroup)?
                    .sign
                        != PredicateSign::Zero;
                }
                if !noncollinear {
                    continue;
                }
                let mut origin = [0.; 3];
                origin[axis] = value;
                let mut u = [0.; 3];
                u[(axis + 1) % 3] = 1.;
                let mut v = [0.; 3];
                v[(axis + 2) % 3] = 1.;
                selected = Some((
                    surface(DirectBodyPlane {
                        origin,
                        u_axis: u,
                        v_axis: v,
                    }),
                    None,
                ));
                break;
            }
        }
    }
    let Some((plane, face)) = selected else {
        return Ok(None);
    };
    let coordinates = PlanarCoordinates::try_new(plane, source.tolerance)
        .map_err(crate::direct_body_source::DirectBodySourceError::PlanarCoordinates)?;
    let mut uv = [[0.; 2]; 2];
    for (side, value) in uv.iter_mut().enumerate() {
        let authoritative = super::native_uv::point(decoded, endpoints, plane, &coordinates, side)?;
        *value = match authoritative {
            Some(uv) => uv,
            None => coordinates
                .project_point(endpoints.points[side])
                .map_err(crate::direct_body_source::DirectBodySourceError::PlanarCoordinates)?,
        };
        // 无原生见证的新XYZ不能因逆投影/再求值静默挪点；有见证则原残差和后续证书仍全核。
        let represented = plane.evaluate(value[0], value[1]);
        if authoritative.is_none()
            && endpoints.vertices[side].is_none()
            && represented != endpoints.points[side]
        {
            return Err(Error::UncertifiedJunction);
        }
        if !matches!(
            rcmg_geometry::point_distance::classify_point_distance_f32(
                represented,
                endpoints.points[side],
                source.tolerance
            ),
            Ok(rcmg_geometry::point_distance::PointDistanceRelation::Within)
        ) {
            return Err(Error::UncertifiedJunction);
        }
    }
    let [start, end] = uv;
    guard::certify(source, decoded, endpoints, plane, uv, ambiguous)?;
    let result = match face {
        Some(at) => super::super::insert_planar_face_line(
            source,
            &source.faces[at].id,
            start,
            end,
            budget,
            allocator,
        ),
        None => super::super::insert_planar_root_line(
            source,
            DirectBodyRootLineRequest {
                plane: DirectBodyPlane {
                    origin: xyz(plane.origin),
                    u_axis: xyz(plane.u_axis),
                    v_axis: xyz(plane.v_axis),
                },
                start,
                end,
                endpoint_vertices: endpoints
                    .vertices
                    .map(|id| id.map(|v| source.vertices[v.0].id.as_str())),
            },
            budget,
            allocator,
        ),
    }?;
    Ok(Some(result))
}
fn contains(plane: PlaneSurface<f32>, points: [XYZ<f32>; 2]) -> Result<bool, Error> {
    for p in points {
        if !point_on_plane_support_f32([plane.origin, plane.u_axis, plane.v_axis], p)
            .map_err(|_| Error::UncertifiedPlaneGroup)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}
fn select(
    current: &mut Option<(PlaneSurface<f32>, Option<usize>)>,
    plane: PlaneSurface<f32>,
    face: Option<usize>,
    ambiguous: &mut bool,
) -> Result<(), Error> {
    if let Some((old, _)) = current {
        let old = [old.origin, old.u_axis, old.v_axis];
        let direct = [plane.origin, plane.u_axis, plane.v_axis];
        let reverse = [plane.origin, plane.u_axis, -plane.v_axis];
        if !same_oriented_plane_support_f32(old, direct)
            .map_err(|_| Error::UncertifiedPlaneGroup)?
            && !same_oriented_plane_support_f32(old, reverse)
                .map_err(|_| Error::UncertifiedPlaneGroup)?
        {
            *ambiguous = true;
        }
    } else {
        *current = Some((plane, face));
    }
    Ok(())
}
fn surface(p: DirectBodyPlane) -> PlaneSurface<f32> {
    let v = |a: [f32; 3]| XYZ::new(a[0], a[1], a[2]);
    PlaneSurface {
        origin: v(p.origin),
        u_axis: v(p.u_axis),
        v_axis: v(p.v_axis),
    }
}
fn xyz(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
