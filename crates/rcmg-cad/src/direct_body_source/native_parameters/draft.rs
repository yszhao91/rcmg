//! 同一候选上的native声明验证；Face与散线仅投影中性数据给同一关系核。
use super::super::{DirectBodyPlane, DirectBodySourceError as Error, validate};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_core::XYZ;
use rcmg_geometry::projection::{
    PreparedPlanarParameterRelationsF32, certify_planar_line_within_f32,
};
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, ParametricCurve2D, SurfaceGeometry, VertexId,
};

/// 发布前同一Plane的真实稠密计划；无字符串ID分配或world近坐标识别。
pub(in crate::direct_body_source) struct NativeParameterDraft {
    pub plane: DirectBodyPlane,
    pub vertices: Vec<(VertexId, [f32; 2])>,
    pub edges: Vec<(EdgeId, ParametricCurve2D)>,
}

/// 多个持久Plane在同一候选中一次准入；完整几何/Face审核不随Plane数重复。
pub(in crate::direct_body_source) fn certify_drafts(
    topology: &BRepTopology,
    drafts: &[NativeParameterDraft],
    tolerance: f32,
) -> Result<(), Error> {
    let vertices = drafts
        .iter()
        .try_fold(0usize, |n, draft| n.checked_add(draft.vertices.len()))
        .ok_or(invalid("native关联表计数溢出"))?;
    let edges = drafts
        .iter()
        .try_fold(0usize, |n, draft| n.checked_add(draft.edges.len()))
        .ok_or(invalid("native关联表计数溢出"))?;
    let entries = super::native_parameter_row_count(drafts.len(), vertices, edges)?;
    if drafts.len() > super::super::MAX_NATIVE_PLANE_SUPPORTS
        || entries > super::super::MAX_NATIVE_PARAMETER_ENTRIES
    {
        return Err(invalid("native关联计划超过来源预算"));
    }
    // 最终v4继承原解析几何家族；在持久ID前跑同一Topo/根/域验证正文。
    let ownership = super::super::roots::explicit_ownership(topology, None)?;
    validate::analytic_with_roots(topology, tolerance, &ownership)?;
    certify_faces(topology, tolerance)?;
    let mut frames = BTreeSet::new();
    for draft in drafts {
        if !frames.insert(super::super::types::native_plane_key(draft.plane)) {
            return Err(invalid("同一native Frame重复计划"));
        }
        certify_rows(topology, draft, tolerance)?;
    }
    Ok(())
}

pub(super) fn certify_rows(
    topology: &BRepTopology,
    draft: &NativeParameterDraft,
    tolerance: f32,
) -> Result<(), Error> {
    let entries = super::native_parameter_row_count(1, draft.vertices.len(), draft.edges.len())?;
    if entries > super::super::MAX_NATIVE_PARAMETER_ENTRIES {
        return Err(invalid("native关联计划超过来源预算"));
    }
    if draft.edges.is_empty() {
        return Err(invalid("native Plane支撑必须由真实Edge拥有"));
    }
    validate::tolerance(tolerance)?;
    validate::plane(draft.plane)?;
    let frame = frame(draft.plane);
    // 原plane/tolerance已验证；只共享Frame准备，逐行残差与真实身份门全部保留。
    let relations = PreparedPlanarParameterRelationsF32::new(&frame, tolerance)
        .map_err(|_| invalid("native Vertex关系超出认证输入域"))?;
    let mut vertices = BTreeMap::new();
    for &(id, uv) in &draft.vertices {
        let vertex = topology
            .vertices
            .get(id.0)
            .ok_or(invalid("native Vertex越界"))?;
        if vertices.insert(id, uv).is_some() {
            return Err(invalid("同Plane重复native Vertex关联"));
        }
        if !relations
            .certify_point(uv, vertex.point)
            .map_err(|_| invalid("native Vertex关系超出认证输入域"))?
        {
            return Err(invalid("native Vertex参数与原world点超出来源精度"));
        }
    }
    let mut used = BTreeSet::new();
    let mut edges = BTreeSet::new();
    for (id, pcurve) in &draft.edges {
        if !edges.insert(*id) {
            return Err(invalid("同Plane重复native Edge关联"));
        }
        let edge = topology.edges.get(id.0).ok_or(invalid("native Edge越界"))?;
        curve_relation(
            &edge.curve,
            edge.parameter_range,
            pcurve,
            |uv, line, range| relations.certify_line(uv, line, range),
        )?;
        for (vertex, t) in [
            (edge.start_vertex, edge.parameter_range.0),
            (edge.end_vertex, edge.parameter_range.1),
        ] {
            let uv = *vertices
                .get(&vertex)
                .ok_or(invalid("native Edge缺真实端点UV关联"))?;
            let expected = pcurve
                .evaluate(t)
                .map_err(|_| invalid("native pcurve端点无法求值"))?;
            if !relations
                .certify_parameters(uv, expected)
                .map_err(|_| invalid("native端点关系输入无效"))?
            {
                return Err(invalid("native端点UV与同边原参数不一致"));
            }
            used.insert(vertex);
        }
    }
    if used.len() != vertices.len() {
        return Err(invalid("native Vertex关联未被同Plane Edge拥有"));
    }
    Ok(())
}

/// v4现有Face pcurve也消费同一全区间数值核；旧1-3原读取验证语义不变。
pub(super) fn certify_faces(topology: &BRepTopology, tolerance: f32) -> Result<(), Error> {
    for pcurve in &topology.pcurves {
        let Some(edge) = topology.edges.get(pcurve.edge_id.0) else {
            return Err(invalid("Face pcurve原Edge越界"));
        };
        let face = topology
            .faces
            .get(pcurve.face_id.0)
            .ok_or(invalid("Face pcurve原Face越界"))?;
        if let SurfaceGeometry::Plane(plane) = face.surface
            && matches!(edge.curve, CurveGeometry::Line { .. })
        {
            curve_relation(
                &edge.curve,
                edge.parameter_range,
                &pcurve.curve,
                |uv, line, range| {
                    certify_planar_line_within_f32(
                        [plane.origin, plane.u_axis, plane.v_axis],
                        uv,
                        line,
                        range,
                        tolerance,
                    )
                },
            )?;
        }
    }
    Ok(())
}

fn curve_relation(
    curve: &CurveGeometry,
    range: (f32, f32),
    pcurve: &ParametricCurve2D,
    certify: impl FnOnce(
        [[f32; 2]; 2],
        [XYZ<f32>; 2],
        [f32; 2],
    ) -> Result<bool, rcmg_geometry::projection::PlanarParameterRelationError>,
) -> Result<(), Error> {
    let (CurveGeometry::Line { start, end }, ParametricCurve2D::Line { origin, direction }) =
        (curve, pcurve)
    else {
        return Err(invalid("native关联首片只接受Line/Plane/Line-pcurve"));
    };
    if !certify([*origin, *direction], [*start, *end], [range.0, range.1])
        .map_err(|_| invalid("native Line全区间输入无效"))?
    {
        return Err(invalid("native Line/Plane全区间残差超出来源精度"));
    }
    Ok(())
}
fn frame(plane: DirectBodyPlane) -> [XYZ<f32>; 3] {
    [plane.origin, plane.u_axis, plane.v_axis].map(validate::xyz)
}
fn invalid(reason: &'static str) -> Error {
    Error::InvalidNativeParameter(reason)
}
