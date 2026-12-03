//! 同一次未发布BRep上的原生关联计划；映射来自稳定身份、原pcurve和TX，不搜索空间坐标。
use super::super::{
    DirectBodySourceError as Error, native_parameters::NativeParameterDraft as Draft, types::*,
};
use super::Preserved;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
use rcmg_topo::{BRepTopology, EdgeId, ExactCompactionMap, ParametricCurve2D, VertexId};
mod faces;
mod install;
mod split;
pub(in crate::direct_body_source) use faces::include_faces;
pub(super) use install::install;
pub(in crate::direct_body_source) use split::split;

pub(in crate::direct_body_source) fn retained(
    previous: &DirectBodySource,
    topology: &BRepTopology,
    preserved: &Preserved,
) -> Result<Vec<Draft>, Error> {
    if !direct_body_source_version_capabilities(previous.version)?.native_parameters {
        return Ok(Vec::new());
    }
    let vertices = preserved
        .iter()
        .filter(|((kind, _), _)| *kind == DirectBodyElementKind::Vertex)
        .map(|((_, at), id)| (id.as_str(), VertexId(*at)))
        .collect::<BTreeMap<_, _>>();
    let edges = preserved
        .iter()
        .filter(|((kind, _), _)| *kind == DirectBodyElementKind::Edge)
        .map(|((_, at), id)| (id.as_str(), EdgeId(*at)))
        .collect::<BTreeMap<_, _>>();
    let mut plans = BTreeMap::new();
    for support in previous.plane_supports.as_ref().ok_or(invalid())? {
        plans.insert(
            support.id.as_str(),
            Draft {
                plane: support.plane,
                vertices: Vec::new(),
                edges: Vec::new(),
            },
        );
    }
    for row in previous.planar_edge_parameters.as_ref().ok_or(invalid())? {
        if let Some(&edge) = edges.get(row.edge_id.as_str()) {
            let DirectBodyPCurveGeometry::Line { origin, direction } = &row.geometry else {
                return Err(invalid());
            };
            plans
                .get_mut(row.plane_id.as_str())
                .ok_or(invalid())?
                .edges
                .push((
                    edge,
                    ParametricCurve2D::Line {
                        origin: *origin,
                        direction: *direction,
                    },
                ));
        }
    }
    for row in previous
        .planar_vertex_parameters
        .as_ref()
        .ok_or(invalid())?
    {
        if let Some(&vertex) = vertices.get(row.vertex_id.as_str()) {
            plans
                .get_mut(row.plane_id.as_str())
                .ok_or(invalid())?
                .vertices
                .push((vertex, row.uv));
        }
    }
    let mut result = Vec::new();
    for mut draft in plans.into_values().filter(|p| !p.edges.is_empty()) {
        let used = draft
            .edges
            .iter()
            .flat_map(|(id, _)| {
                let e = &topology.edges[id.0];
                [e.start_vertex, e.end_vertex]
            })
            .collect::<BTreeSet<_>>();
        draft.vertices.retain(|(id, _)| used.contains(id));
        result.push(draft);
    }
    Ok(result)
}

pub(in crate::direct_body_source) fn remap(plans: &mut Vec<Draft>, map: &ExactCompactionMap) {
    for plan in plans.iter_mut() {
        plan.vertices = plan
            .vertices
            .iter()
            .filter_map(|(id, uv)| {
                map.vertices
                    .get(id.0)
                    .copied()
                    .flatten()
                    .map(|id| (id, *uv))
            })
            .collect();
        plan.edges = plan
            .edges
            .iter()
            .filter_map(|(id, c)| {
                map.edges
                    .get(id.0)
                    .copied()
                    .flatten()
                    .map(|id| (id, c.clone()))
            })
            .collect();
    }
    plans.retain(|p| !p.edges.is_empty());
}

pub(in crate::direct_body_source) fn entry_count(plans: &[Draft]) -> Result<usize, Error> {
    let (vertices, edges) = plans
        .iter()
        .try_fold((0usize, 0usize), |(v, e), p| {
            Some((
                v.checked_add(p.vertices.len())?,
                e.checked_add(p.edges.len())?,
            ))
        })
        .ok_or(invalid())?;
    super::super::native_parameters::native_parameter_row_count(plans.len(), vertices, edges)
}
pub(in crate::direct_body_source) fn invalid() -> Error {
    Error::InvalidNativeParameter("原生计划缺失真实映射或关联")
}
