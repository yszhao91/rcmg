//! 原生关联仅按真实稳定V/E归属投影、保留和合回；不从world坐标猜Plane或身份。
use super::super::{DirectBodySourceError as Error, types::*};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

/// 同一合法来源的稠密closure提取已保留原稳定ID；关联按这些原ID投影。
pub(in crate::direct_body_source) fn project(
    source: &DirectBodySource,
    target: &mut DirectBodySource,
) -> Result<(), Error> {
    if !direct_body_source_version_capabilities(source.version)?.native_parameters {
        return Ok(());
    }
    target.plane_supports = source.plane_supports.clone();
    target.planar_vertex_parameters = source.planar_vertex_parameters.clone();
    target.planar_edge_parameters = source.planar_edge_parameters.clone();
    retain(target)
}

/// 只退役已不存在的真实V/E声明和无Edge拥有的支撑；删Face后的存续散边仍保原参数。
pub(in crate::direct_body_source) fn retain(source: &mut DirectBodySource) -> Result<(), Error> {
    if !direct_body_source_version_capabilities(source.version)?.native_parameters {
        return Ok(());
    }
    let edges = source
        .edges
        .iter()
        .map(|e| {
            (
                e.id.as_str(),
                (e.start_vertex.as_str(), e.end_vertex.as_str()),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let vertices = source
        .vertices
        .iter()
        .map(|v| v.id.as_str())
        .collect::<BTreeSet<_>>();
    let rows = source.planar_edge_parameters.as_mut().ok_or(invalid())?;
    rows.retain(|row| edges.contains_key(row.edge_id.as_str()));
    let mut used = BTreeSet::new();
    let mut planes = BTreeSet::new();
    for row in rows {
        let &(a, b) = edges.get(row.edge_id.as_str()).ok_or(invalid())?;
        planes.insert(row.plane_id.clone());
        used.insert((row.plane_id.clone(), a));
        used.insert((row.plane_id.clone(), b));
    }
    source
        .planar_vertex_parameters
        .as_mut()
        .ok_or(invalid())?
        .retain(|row| {
            vertices.contains(row.vertex_id.as_str())
                && used.contains(&(row.plane_id.clone(), row.vertex_id.as_str()))
        });
    source
        .plane_supports
        .as_mut()
        .ok_or(invalid())?
        .retain(|p| planes.contains(&p.id));
    Ok(())
}

/// 工作域与补集可以共享同一稳定Vertex/支撑，只有逐值相同的原记录可合并。
pub(in crate::direct_body_source) fn merge(
    target: &mut DirectBodySource,
    planes: Option<Vec<DirectBodyPlaneSupport>>,
    vertices: Option<Vec<DirectBodyPlanarVertexParameter>>,
    edges: Option<Vec<DirectBodyPlanarEdgeParameter>>,
) -> Result<(), Error> {
    if !direct_body_source_version_capabilities(target.version)?.native_parameters {
        return Ok(());
    }
    merge_rows(
        target.plane_supports.get_or_insert_with(Vec::new),
        planes,
        |p| p.id.clone(),
    )?;
    merge_rows(
        target.planar_vertex_parameters.get_or_insert_with(Vec::new),
        vertices,
        |v| (v.plane_id.clone(), v.vertex_id.clone()),
    )?;
    merge_rows(
        target.planar_edge_parameters.get_or_insert_with(Vec::new),
        edges,
        |e| (e.plane_id.clone(), e.edge_id.clone()),
    )?;
    retain(target)
}

fn merge_rows<T: PartialEq, K: Ord>(
    target: &mut Vec<T>,
    incoming: Option<Vec<T>>,
    key: impl Fn(&T) -> K,
) -> Result<(), Error> {
    let mut slots = target
        .iter()
        .enumerate()
        .map(|(at, row)| (key(row), at))
        .collect::<BTreeMap<_, _>>();
    for row in incoming.into_iter().flatten() {
        let identity = key(&row);
        if let Some(&at) = slots.get(&identity) {
            if target[at] != row {
                return Err(invalid());
            }
        } else {
            slots.insert(identity, target.len());
            target.push(row);
        }
    }
    Ok(())
}
fn invalid() -> Error {
    Error::InvalidNativeParameter("原生关联投影/合回遇缺表、歧义或冲突身份")
}

#[cfg(test)]
mod tests;
