//! v4持久声明到同次稠密事实的薄投影；数值准入只调用唯一draft认证正文。
use super::super::{DirectBodySourceError as Error, index, types::*};
use super::draft::{NativeParameterDraft, certify_faces, certify_rows};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_topo::{BRepTopology, EdgeId, ParametricCurve2D, VertexId};

/// 只计三张表的真实行数；完整Source/跨来源预算由原调用者统一聚合。
pub fn native_parameter_entry_count(source: &DirectBodySource) -> Result<usize, Error> {
    native_parameter_row_count(
        source.plane_supports.as_ref().map_or(0, Vec::len),
        source.planar_vertex_parameters.as_ref().map_or(0, Vec::len),
        source.planar_edge_parameters.as_ref().map_or(0, Vec::len),
    )
}

/// 发布前稠密计划与持久Source共用的唯一三表行计数；不授几何或预算资格。
pub(in crate::direct_body_source) fn native_parameter_row_count(
    planes: usize,
    vertices: usize,
    edges: usize,
) -> Result<usize, Error> {
    planes
        .checked_add(vertices)
        .and_then(|n| n.checked_add(edges))
        .ok_or(invalid("native关联表计数溢出"))
}

/// 在Topology/native索引分配前只读检查版本、表存在性与完整关联表预算。
pub(in crate::direct_body_source) fn preflight(source: &DirectBodySource) -> Result<(), Error> {
    let capabilities = direct_body_source_version_capabilities(source.version)?;
    if !capabilities.native_parameters {
        if source.plane_supports.is_some()
            || source.planar_vertex_parameters.is_some()
            || source.planar_edge_parameters.is_some()
        {
            return Err(invalid("旧版本不能包含v4原生参数声明"));
        }
        return Ok(());
    }
    let planes = source
        .plane_supports
        .as_ref()
        .ok_or(invalid("v4缺Plane支撑表"))?;
    source
        .planar_vertex_parameters
        .as_ref()
        .ok_or(invalid("v4缺Vertex参数表"))?;
    source
        .planar_edge_parameters
        .as_ref()
        .ok_or(invalid("v4缺Edge参数表"))?;
    if planes.len() > MAX_NATIVE_PLANE_SUPPORTS
        || native_parameter_entry_count(source)? > MAX_NATIVE_PARAMETER_ENTRIES
    {
        return Err(invalid("native关联表超过来源预算"));
    }
    Ok(())
}

pub(in crate::direct_body_source) fn decode(
    source: &DirectBodySource,
    topology: &BRepTopology,
    index: &DirectBodyIndex,
) -> Result<DecodedNativeParameters, Error> {
    preflight(source)?;
    if !direct_body_source_version_capabilities(source.version)?.native_parameters {
        return Ok(DecodedNativeParameters::default());
    }
    let planes = source
        .plane_supports
        .as_ref()
        .expect("原preflight已验证表存在");
    let vertices = source
        .planar_vertex_parameters
        .as_ref()
        .expect("原preflight已验证表存在");
    let edges = source
        .planar_edge_parameters
        .as_ref()
        .expect("原preflight已验证表存在");
    let mut plane_ids = BTreeMap::new();
    let mut frames = BTreeSet::new();
    let mut drafts = Vec::with_capacity(planes.len());
    let analytic_ids = source
        .analytic_curves
        .iter()
        .flatten()
        .map(|support| support.id.as_str())
        .collect::<BTreeSet<_>>();
    for (at, support) in planes.iter().enumerate() {
        index::validate_id(&support.id)?;
        if index.contains_key(&support.id)
            || analytic_ids.contains(support.id.as_str())
            || plane_ids.insert(support.id.as_str(), at).is_some()
        {
            return Err(Error::InvalidStableId(support.id.clone()));
        }
        if !frames.insert(super::super::types::native_plane_key(support.plane)) {
            return Err(invalid("同一native Frame重复声明不同Plane身份"));
        }
        drafts.push(NativeParameterDraft {
            plane: support.plane,
            vertices: Vec::new(),
            edges: Vec::new(),
        });
    }
    let mut decoded = DecodedNativeParameters::default();
    for row in vertices {
        let plane = *plane_ids
            .get(row.plane_id.as_str())
            .ok_or_else(|| Error::MissingReference(row.plane_id.clone()))?;
        let vertex = index::locate(index, &row.vertex_id, DirectBodyElementKind::Vertex)?;
        if decoded.vertices.insert((plane, vertex), row.uv).is_some() {
            return Err(invalid("同Plane重复native Vertex关联"));
        }
        drafts[plane].vertices.push((VertexId(vertex), row.uv));
    }
    for row in edges {
        let plane = *plane_ids
            .get(row.plane_id.as_str())
            .ok_or_else(|| Error::MissingReference(row.plane_id.clone()))?;
        let edge = index::locate(index, &row.edge_id, DirectBodyElementKind::Edge)?;
        let actual = topology.edges[edge].parameter_range;
        if row.parameter_range.map(f32::to_bits) != [actual.0.to_bits(), actual.1.to_bits()] {
            return Err(invalid("native Edge声明必须逐值保持原有向裁剪参数"));
        }
        let DirectBodyPCurveGeometry::Line { origin, direction } = &row.geometry else {
            return Err(invalid("native Edge声明首片只接受Line参数曲线"));
        };
        let curve = ParametricCurve2D::Line {
            origin: *origin,
            direction: *direction,
        };
        if decoded.edges.insert((plane, edge), curve.clone()).is_some() {
            return Err(invalid("同Plane重复native Edge关联"));
        }
        drafts[plane].edges.push((EdgeId(edge), curve));
    }
    certify_faces(topology, source.tolerance)?;
    for draft in &drafts {
        if draft.edges.is_empty() {
            return Err(invalid("native Plane支撑未被真实Edge拥有"));
        }
        certify_rows(topology, draft, source.tolerance)?;
    }
    for &(plane, edge) in decoded.edges.keys() {
        decoded.edge_planes.entry(edge).or_default().push(plane);
    }
    decoded.planes = planes.clone();
    Ok(decoded)
}

fn invalid(reason: &'static str) -> Error {
    Error::InvalidNativeParameter(reason)
}
