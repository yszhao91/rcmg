//! 参数权威按原v4索引或同Face原pcurve取得；legacy只保旧严格投影合同，不近坐标猜ID。
use super::*;
use alloc::collections::BTreeMap;
use rcmg_topo::{ParametricCurve2D, VertexId};
mod candidates;

pub(in crate::direct_body_source) struct Parameters {
    pub vertices: BTreeMap<VertexId, [f32; 2]>,
    pub curves: BTreeMap<EdgeId, ParametricCurve2D>,
    aliases: BTreeMap<[u32; 2], Option<VertexId>>,
}
impl Parameters {
    pub fn new(
        decoded: &DecodedDirectBody,
        plane: PlaneSurface<f32>,
        coordinates: &PlanarCoordinates,
        edges: &[EdgeId],
        faces: &[FaceId],
        tolerance: f32,
    ) -> Result<Self, Error> {
        let native = decoded.native_parameters.plane_index(value(plane));
        let mut result = Self {
            vertices: BTreeMap::new(),
            curves: BTreeMap::new(),
            aliases: BTreeMap::new(),
        };
        let candidates = candidates::collect(decoded, plane, coordinates, edges, faces, tolerance)?;
        let mut authoritative = BTreeSet::new();
        // 同一工作Frame的原生Vertex声明优先；不会从旧World坐标猜回作者UV。
        if let Some(handle) = native {
            for &id in edges {
                let e = &decoded.topology.edges[id.0];
                for vertex in [e.start_vertex, e.end_vertex] {
                    if let Some(uv) = decoded.native_parameters.vertex_uv(handle, vertex) {
                        result.vertices.insert(vertex, uv);
                        authoritative.insert(vertex);
                    }
                }
            }
        }
        let mut ordered = candidates.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|(id, candidate)| (candidate.rank, **id));
        for (_, candidate) in &ordered {
            for &(id, uv) in &candidate.vertices {
                if candidate.rank == 0
                    && !authoritative.contains(&id)
                    && result.vertices.get(&id).is_some_and(|old| *old != uv)
                {
                    return Err(Error::UncertifiedJunction);
                }
                result.vertices.entry(id).or_insert(uv);
            }
        }
        // 不同真实身份在工作UV表示坍缩时整组拒绝；不能借转换后的坐标把它们焊成一节点。
        let mut canonical = BTreeMap::new();
        for (&id, &uv) in &result.vertices {
            if canonical
                .insert(uv_key(uv), id)
                .is_some_and(|old| old != id)
            {
                return Err(Error::UncertifiedJunction);
            }
        }
        let frame = [plane.origin, plane.u_axis, plane.v_axis];
        // 空批次不新增Frame门；先保原第一条canonical_curve的错误顺序。
        let mut relations = None;
        for (&id, candidate) in &candidates {
            let e = &decoded.topology.edges[id.0];
            let uv = [
                result.vertices[&e.start_vertex],
                result.vertices[&e.end_vertex],
            ];
            let curve = candidates::canonical_curve(candidate, uv, e.parameter_range)?;
            if relations.is_none() {
                relations = Some(
                    rcmg_geometry::projection::PreparedPlanarParameterRelationsF32::new(
                        &frame, tolerance,
                    )
                    .map_err(|_| Error::UncertifiedJunction)?,
                );
            }
            candidates::certify(
                decoded,
                id,
                &curve,
                uv,
                relations.as_ref().expect("本条原Frame已准备"),
            )?;
            result.curves.insert(id, curve);
        }
        // 旧公开Face Line没有ID参数；唯一严格公共project UV仍绑定同次Scope真实Vertex。
        // 仅登记明确的native值/原公开投影值，不按距离、epsilon或最近点提名身份。
        for (&id, &uv) in &result.vertices {
            let projected = coordinates
                .project_point(decoded.topology.vertices[id.0].point)
                .ok();
            for uv in core::iter::once(uv).chain(projected) {
                let slot = result.aliases.entry(uv_key(uv)).or_insert(Some(id));
                if slot.is_some_and(|old| old != id) {
                    *slot = None;
                }
            }
        }
        Ok(result)
    }
    pub fn input(
        &self,
        decoded: &DecodedDirectBody,
        coordinates: &PlanarCoordinates,
        plane: PlaneSurface<f32>,
        uv: [f32; 2],
        id: Option<&str>,
    ) -> Result<([f32; 2], XYZ<f32>), Error> {
        if uv.into_iter().any(|n| !n.is_finite()) {
            return Err(Error::NonFiniteInput);
        }
        let known = if let Some(id) = id {
            let at = index::locate(&decoded.index, id, Kind::Vertex)
                .map_err(|_| Error::UncertifiedJunction)?;
            let native = *self
                .vertices
                .get(&VertexId(at))
                .ok_or(Error::UncertifiedJunction)?;
            let point = decoded.topology.vertices[at].point;
            // 原公开API对明确旧Vertex接受原project_point输出；身份固定后归一为nativeUV。
            if uv != native
                && coordinates
                    .project_point(point)
                    .map_err(SourceError::PlanarCoordinates)?
                    != uv
            {
                return Err(Error::UncertifiedJunction);
            }
            Some((VertexId(at), native))
        } else {
            match self.aliases.get(&uv_key(uv)) {
                Some(Some(id)) => Some((
                    *id,
                    *self.vertices.get(id).ok_or(Error::UncertifiedJunction)?,
                )),
                Some(None) => return Err(Error::UncertifiedJunction),
                None => None,
            }
        };
        if let Some((id, native)) = known {
            Ok((native, decoded.topology.vertices[id.0].point))
        } else {
            Ok((
                uv,
                plane.origin + plane.u_axis * uv[0] + plane.v_axis * uv[1],
            ))
        }
    }
}

/// 明确原生支撑经严格关系加入工作组；近共面声明不能借模型容差入组。
pub(super) fn declared_member(
    decoded: &DecodedDirectBody,
    plane: PlaneSurface<f32>,
    edge: EdgeId,
) -> Result<Option<bool>, Error> {
    for handle in decoded.native_parameters.edge_planes(edge) {
        let other = decoded
            .native_parameters
            .plane(handle)
            .ok_or(Error::UncertifiedPlaneGroup)?;
        let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
        let other = PlaneSurface {
            origin: xyz(other.origin),
            u_axis: xyz(other.u_axis),
            v_axis: xyz(other.v_axis),
        };
        if super::frames::parity(plane, other)?.is_some() {
            return Ok(Some(true));
        }
    }
    // 一条Line可处于两个相交Plane；其它声明不覆盖原legacy严格交线资格。
    Ok(None)
}
pub(super) fn value(plane: PlaneSurface<f32>) -> crate::direct_body_source::DirectBodyPlane {
    let xyz = |p: XYZ<f32>| [p.x, p.y, p.z];
    crate::direct_body_source::DirectBodyPlane {
        origin: xyz(plane.origin),
        u_axis: xyz(plane.u_axis),
        v_axis: xyz(plane.v_axis),
    }
}

fn uv_key(uv: [f32; 2]) -> [u32; 2] {
    // 原浮点值相等合同保±0等价；其余位值严格一致，绝不做量化/容差桶。
    uv.map(|v| if v == 0. { 0 } else { v.to_bits() })
}
