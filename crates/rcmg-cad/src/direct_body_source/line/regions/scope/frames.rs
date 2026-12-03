//! 严格几何支撑与Face有效方向；不把Frame镜像当成另一几何层或改写原sense。
use super::*;
pub(super) fn parity(a: PlaneSurface<f32>, b: PlaneSurface<f32>) -> Result<Option<bool>, Error> {
    use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32 as relation;
    let a = [a.origin, a.u_axis, a.v_axis];
    let b = [b.origin, b.u_axis, b.v_axis];
    if relation(a, b).map_err(|_| Error::UncertifiedPlaneGroup)? {
        return Ok(Some(false));
    }
    if relation(a, [b[0], b[1], -b[2]]).map_err(|_| Error::UncertifiedPlaneGroup)? {
        return Ok(Some(true));
    }
    Ok(None)
}
pub(super) fn members(
    decoded: &DecodedDirectBody,
    plane: PlaneSurface<f32>,
    coordinates: &PlanarCoordinates,
    target: Option<FaceId>,
) -> Result<(Vec<FaceId>, BTreeSet<EdgeId>, FaceOrientation), Error> {
    let mut faces = Vec::new();
    let mut edges = BTreeSet::new();
    let mut effective = target.map(|id| decoded.topology.faces[id.0].orientation);
    for (at, face) in decoded.topology.faces.iter().enumerate() {
        let SurfaceGeometry::Plane(other) = face.surface else {
            continue;
        };
        let Some(reversed) = parity(plane, other)? else {
            continue;
        };
        // 本缓存仅转换原Frame；每条pcurve仍由Parameters按整trim原长度预算认证。
        coordinates
            .frame_map(other)
            .map_err(SourceError::PlanarCoordinates)?;
        let orientation = if reversed {
            opposite(face.orientation)
        } else {
            face.orientation
        };
        if effective.is_some_and(|old| old != orientation) {
            return Err(Error::UncertifiedPlaneGroup);
        }
        effective = Some(orientation);
        faces.push(FaceId(at));
        for ring in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            for use_ in &decoded.topology.loops[ring.0].edges {
                edges.insert(use_.edge_id);
            }
        }
    }
    Ok((faces, edges, effective.unwrap_or(FaceOrientation::Forward)))
}
fn opposite(o: FaceOrientation) -> FaceOrientation {
    match o {
        FaceOrientation::Forward => FaceOrientation::Reversed,
        FaceOrientation::Reversed => FaceOrientation::Forward,
    }
}
