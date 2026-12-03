//! 全段Surface关系的有限准入；曲线分离不冒面分离，常u母线仍借原native整段资格。
use super::*;
mod plane;
use rcmg_geometry::{Box3, Point3};
use rcmg_topo::{
    BRepEdge, CurveGeometry, EdgeId, ParameterFaceLocation, ParametricCurve2D, SurfaceGeometry,
};

pub(super) fn certify(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    endpoints: &mut Endpoints,
) -> Result<(), Error> {
    let points = endpoints
        .points
        .map(|p| Point3::new(f64::from(p.x), f64::from(p.y), f64::from(p.z)));
    let pending = Box3::from_points(&points).ok_or(Error::UncertifiedJunction)?;
    let mut owner = None;
    for (at, face) in decoded.topology.faces.iter().enumerate() {
        let bounds = crate::exact_face_bounds::bounded_line_arc_face_bounds(
            &decoded.topology,
            FaceId(at),
            source.tolerance,
        )
        .ok_or(Error::UncertifiedJunction)?;
        if !bounds.intersects(&pending) {
            continue;
        }
        if let SurfaceGeometry::Plane(plane) = face.surface {
            plane::certify(source, decoded, endpoints, FaceId(at), plane)?;
            continue;
        }
        let SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::CircularArc { .. },
            ..
        } = &face.surface
        else {
            return Err(Error::UnsupportedIntersection);
        };
        let id = FaceId(at);
        let mut uv = [[0.; 2]; 2];
        for (side, value) in uv.iter_mut().enumerate() {
            *value = match endpoints.native[side] {
                Some(NativePoint::Face(face, uv)) if face == id => uv,
                // 仅原完整身份/关系核已锁定的真实Vertex可恢复Face参数；不补近点Key。
                None if endpoints.vertices[side].is_some() => super::face_point::prepare(
                    source,
                    decoded,
                    &mut endpoints.domains,
                    id,
                    endpoints.points[side],
                    None,
                )?
                .ok_or(Error::UnsupportedIntersection)?,
                _ => return Err(Error::UnsupportedIntersection),
            };
        }
        // 逆参数u只是候选，不要求其RN位型恰等于原Face见证。以原见证u尝试恒u族，
        // 原Vertex XYZ/Key不变；每点须再次获Surface残差/trim资格，后面还须整段wall证书。
        let anchor = endpoints
            .native
            .iter()
            .find_map(|p| match p {
                Some(NativePoint::Face(face, uv)) if *face == id => Some(*uv),
                _ => None,
            })
            .unwrap_or(uv[0]);
        for (side, value) in uv.iter_mut().enumerate() {
            if endpoints.native[side].is_none() {
                *value = super::face_point::prepare(
                    source,
                    decoded,
                    &mut endpoints.domains,
                    id,
                    endpoints.points[side],
                    Some([anchor[0], value[1]]),
                )?
                .ok_or(Error::UnsupportedIntersection)?;
            }
        }
        let [first, last] = uv;
        if first[0] != last[0] {
            return Err(Error::UnsupportedIntersection);
        }
        let SurfaceGeometry::CurveExtrusion { profile, direction } = &face.surface else {
            unreachable!();
        };
        let native = ParametricCurve2D::Line {
            origin: first,
            direction: [0., last[1] - first[1]],
        };
        let edge = BRepEdge::new(
            EdgeId(0),
            VertexId(0),
            VertexId(1),
            CurveGeometry::Line {
                start: endpoints.points[0],
                end: endpoints.points[1],
            },
            (0., 1.),
        );
        // 此原核证明常u仿射族的整段对应和原残差；此临时映射绝不写为Face pcurve。
        crate::direct_body_source::analytic::certify_wall_geometry(
            &edge,
            &native,
            profile,
            *direction,
            source.tolerance,
        )?;
        let domain = endpoints
            .domains
            .get(&FaceId(at))
            .ok_or(Error::UncertifiedJunction)?;
        let period = rcmg_topo::surface_u_period(&face.surface);
        if [first, last]
            .iter()
            .any(|uv| domain.classify_periodic(*uv, period) != ParameterFaceLocation::Inside)
            || !domain.segment_crossings(first, last, period).is_empty()
        {
            return Err(Error::UnsupportedIntersection);
        }
        // 不挑第一个候选：全源循环必须完成；第二个获证Face关联仍是本片未知歧义。
        if owner.replace(id).is_some() {
            return Err(Error::UnsupportedIntersection);
        }
    }
    Ok(())
}
