//! 一个真实Edge的原生参数来源选择/工作域构造；稳定Vertex身份先于二维表示。
use super::*;
use rcmg_topo::CurveGeometry;

pub(super) struct Candidate {
    pub curve: ParametricCurve2D,
    pub vertices: [(VertexId, [f32; 2]); 2],
    pub rank: u8,
}
pub(super) fn collect(
    decoded: &DecodedDirectBody,
    plane: PlaneSurface<f32>,
    coordinates: &PlanarCoordinates,
    edges: &[EdgeId],
    faces: &[FaceId],
    tolerance: f32,
) -> Result<BTreeMap<EdgeId, Candidate>, Error> {
    let mut origins = BTreeMap::new();
    for &face in faces {
        let SurfaceGeometry::Plane(native) = decoded.topology.faces[face.0].surface else {
            return Err(Error::UnsupportedSource);
        };
        let rank = u8::from(native != plane);
        for row in decoded
            .topology
            .pcurves
            .iter()
            .filter(|p| p.face_id == face)
        {
            let entry = origins
                .entry(row.edge_id)
                .or_insert((rank, native, &row.curve));
            if rank < entry.0 {
                *entry = (rank, native, &row.curve);
            }
        }
    }
    let mut result = BTreeMap::new();
    let mut maps = BTreeMap::new();
    for &id in edges {
        let e = &decoded.topology.edges[id.0];
        let mut declared = None;
        for handle in decoded.native_parameters.edge_planes(id) {
            let raw = decoded
                .native_parameters
                .plane(handle)
                .ok_or(Error::UncertifiedPlaneGroup)?;
            let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
            let native = PlaneSurface {
                origin: xyz(raw.origin),
                u_axis: xyz(raw.u_axis),
                v_axis: xyz(raw.v_axis),
            };
            if super::super::frames::parity(plane, native)?.is_none() {
                continue;
            }
            let rank = u8::from(native != plane);
            if declared.as_ref().is_none_or(|(old, _, _)| rank < *old) {
                declared = Some((rank, native, handle));
            }
        }
        let (rank, native, curve, handle) = if let Some((rank, native, handle)) =
            declared.filter(|(rank, _, _)| origins.get(&id).is_none_or(|old| *rank <= old.0))
        {
            (
                rank,
                native,
                decoded
                    .native_parameters
                    .edge_curve(handle, id)
                    .ok_or(Error::UncertifiedJunction)?
                    .clone(),
                Some(handle),
            )
        } else if let Some(&(rank, native, curve)) = origins.get(&id) {
            (rank, native, (*curve).clone(), None)
        } else {
            (
                0,
                plane,
                crate::exact_planar_pcurve::project_planar_curve(
                    &e.curve,
                    e.parameter_range,
                    plane,
                    tolerance,
                )
                .map_err(SourceError::PlanarCoordinates)?,
                None,
            )
        };
        let key = crate::direct_body_source::types::native_plane_key(super::value(native));
        let mapping = if let Some(mapping) = maps.get(&key) {
            *mapping
        } else {
            let mapping = coordinates
                .frame_map(native)
                .map_err(SourceError::PlanarCoordinates)?;
            maps.insert(key, mapping);
            mapping
        };
        let id_for_edge = id;
        let vertices = [
            (e.start_vertex, e.parameter_range.0),
            (e.end_vertex, e.parameter_range.1),
        ]
        .map(|(id, t)| {
            let uv = if handle.is_none() && !origins.contains_key(&id_for_edge) {
                coordinates
                    .project_point(decoded.topology.vertices[id.0].point)
                    .map_err(SourceError::PlanarCoordinates)?
            } else {
                handle
                    .and_then(|h| decoded.native_parameters.vertex_uv(h, id))
                    .map(Ok)
                    .unwrap_or_else(|| curve.evaluate(t).map_err(|_| Error::UncertifiedJunction))?
            };
            Ok((
                id,
                mapping.point(uv).map_err(SourceError::PlanarCoordinates)?,
            ))
        })
        .into_iter()
        .collect::<Result<Vec<_>, Error>>()?;
        result.insert(
            id,
            Candidate {
                rank,
                curve: mapping
                    .curve(&curve)
                    .map_err(SourceError::PlanarCoordinates)?,
                vertices: [vertices[0], vertices[1]],
            },
        );
    }
    Ok(result)
}
/// 只有同一真实VertexId的临时表示可归一；不改原WorldLine、trim或另一ID。
pub(super) fn canonical_curve(
    candidate: &Candidate,
    uv: [[f32; 2]; 2],
    range: (f32, f32),
) -> Result<ParametricCurve2D, Error> {
    if candidate.rank == 0
        || [
            candidate.curve.evaluate(range.0),
            candidate.curve.evaluate(range.1),
        ]
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| Error::UncertifiedJunction)?
            == uv
    {
        return Ok(candidate.curve.clone());
    }
    let direction = core::array::from_fn(|at| (uv[1][at] - uv[0][at]) / (range.1 - range.0));
    let origin = core::array::from_fn(|at| uv[0][at] - direction[at] * range.0);
    Ok(ParametricCurve2D::Line { origin, direction })
}
pub(super) fn certify(
    decoded: &DecodedDirectBody,
    id: EdgeId,
    curve: &ParametricCurve2D,
    uv: [[f32; 2]; 2],
    relations: &rcmg_geometry::projection::PreparedPlanarParameterRelationsF32<'_>,
) -> Result<(), Error> {
    let e = &decoded.topology.edges[id.0];
    let CurveGeometry::Line { start, end } = e.curve else {
        return Err(Error::UnsupportedSource);
    };
    let ParametricCurve2D::Line { origin, direction } = curve else {
        return Err(Error::UnsupportedSource);
    };
    if !relations
        .certify_line(
            [*origin, *direction],
            [start, end],
            [e.parameter_range.0, e.parameter_range.1],
        )
        .map_err(|_| Error::UncertifiedJunction)?
    {
        return Err(Error::UncertifiedJunction);
    }
    for (at, id) in [e.start_vertex, e.end_vertex].into_iter().enumerate() {
        let vertex = &decoded.topology.vertices[id.0];
        // 原native声明按Source长度预算认证；零tol顶点的World值依旧保真不重写。
        if !relations
            .certify_point(uv[at], vertex.point)
            .map_err(|_| Error::UncertifiedJunction)?
        {
            return Err(Error::UncertifiedJunction);
        }
    }
    Ok(())
}
