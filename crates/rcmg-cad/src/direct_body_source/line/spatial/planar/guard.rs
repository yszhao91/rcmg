//! 通用Line调用专用二维核之前，原Plane外的所有旧几何必须获证无额外空间影响。
use super::super::*;
use super::{cap, contact, members};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_geometry::{
    Box3, Point3,
    line_incidence::{LineIncidence3DExact, certify_line_incidence_3d_exact_f32},
};
use rcmg_surface::PlaneSurface;
use rcmg_topo::BRepPCurve;

pub(super) fn certify(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    endpoints: &Endpoints,
    plane: PlaneSurface<f32>,
    uv: [[f32; 2]; 2],
    ambiguous: bool,
) -> Result<(), Error> {
    let group = members::collect(decoded, plane)?;
    let frame = [plane.origin, plane.u_axis, plane.v_axis];
    let bounds = uv.map(|p| {
        rcmg_geometry::plane_frame_relation::frame_point_interval_f32(frame, p)
            .map_err(|_| Error::UncertifiedPlaneGroup)
    });
    let [a, b] = bounds;
    let a = a?;
    let b = b?;
    let v = |a: [rcmg_scalar::Interval64; 3], upper: bool| {
        Point3::new(
            if upper { a[0].upper() } else { a[0].lower() },
            if upper { a[1].upper() } else { a[1].lower() },
            if upper { a[2].upper() } else { a[2].lower() },
        )
    };
    let xyz = |p: XYZ<f32>| Point3::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
    let pending = Box3::from_points(&[
        v(a, false),
        v(a, true),
        v(b, false),
        v(b, true),
        xyz(endpoints.points[0]),
        xyz(endpoints.points[1]),
    ])
    .ok_or(Error::UncertifiedJunction)?;
    let exact = uv
        .into_iter()
        .zip(endpoints.points)
        .map(|(uv, p)| {
            rcmg_geometry::plane_frame_relation::frame_point_matches_f32(frame, uv, p)
                .map_err(|_| Error::UncertifiedPlaneGroup)
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .all(|same| same);
    let covered = if exact {
        members::covered(decoded, &group, endpoints.points)?
    } else {
        None
    };
    if ambiguous && covered.is_none() {
        return Err(Error::UnsupportedIntersection);
    }
    for edge in &decoded.topology.edges {
        if group.edges.contains(&edge.id) {
            continue;
        }
        let (min, max) = rcmg_topo::analytic_curve_bounds(&edge.curve, edge.parameter_range)
            .ok_or(Error::UncertifiedJunction)?;
        let old = [
            min,
            max,
            decoded.topology.vertices[edge.start_vertex.0].point,
            decoded.topology.vertices[edge.end_vertex.0].point,
        ]
        .map(xyz);
        if !pending.intersects(&Box3::from_points(&old).ok_or(Error::UncertifiedJunction)?) {
            continue;
        }
        if !exact {
            return Err(Error::UncertifiedJunction);
        }
        let old =
            members::segment(&decoded.topology, edge).ok_or(Error::UnsupportedIntersection)?;
        match certify_line_incidence_3d_exact_f32(endpoints.points.map(array), old.map(array))
            .map_err(|_| Error::UncertifiedJunction)?
        {
            LineIncidence3DExact::Disjoint => {}
            LineIncidence3DExact::Point(point) => {
                let actual = point
                    .round_point()
                    .map_err(|_| Error::UncertifiedJunction)?;
                let [_, parameter] = point.into_parameters();
                let endpoint = [false, true]
                    .into_iter()
                    .find(|&end| parameter.compare_endpoint(end) == core::cmp::Ordering::Equal);
                let Some(end) = endpoint else {
                    return Err(Error::UnsupportedIntersection);
                };
                let vertex = if end {
                    edge.end_vertex
                } else {
                    edge.start_vertex
                };
                if !group.vertices.contains(&vertex)
                    || array(decoded.topology.vertices[vertex.0].point) != actual
                {
                    return Err(Error::UnsupportedIntersection);
                }
                // 这个同Key本已属于Plane图，原Split消费该原节点；不从空间近点补Key。
            }
            LineIncidence3DExact::Overlap(_) => return Err(Error::UnsupportedIntersection),
        }
    }
    let mut pcurves: BTreeMap<FaceId, Vec<&BRepPCurve>> = BTreeMap::new();
    for p in &decoded.topology.pcurves {
        pcurves.entry(p.face_id).or_default().push(p);
    }
    for face in &decoded.topology.faces {
        if group.faces.contains(&face.id) {
            continue;
        }
        let bounds = crate::exact_face_bounds::bounded_line_arc_face_bounds(
            &decoded.topology,
            face.id,
            source.tolerance,
        )
        .ok_or(Error::UncertifiedJunction)?;
        if !bounds.intersects(&pending) {
            continue;
        }
        let shared = covered.is_some_and(|edge| members::owns(decoded, face.id, edge));
        if shared {
            continue;
        }
        if exact && contact::endpoint_only(decoded, face.id, &group, endpoints.points)? {
            continue;
        }
        if cap::boundary_only(
            decoded,
            face.id,
            plane,
            &group,
            pcurves.get(&face.id).map_or(&[], Vec::as_slice),
        )? {
            continue;
        }
        return Err(Error::UnsupportedIntersection);
    }
    Ok(())
}
fn array(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
