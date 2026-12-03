//! 仅组合原挤出来源与真实缝合typed映射；保base身份，不按位置猜稳定引用。
use super::*;
use crate::{ExactExtrudeResult, exact_brep_sewing::ExactBRepSewingResult};
use alloc::collections::BTreeMap;
use rcmg_topo::{FaceId, LoopId};

type OpenShellLineage = (identity::Preserved, FaceId, Vec<(String, LoopId)>);

pub(super) fn map(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    extruded: &ExactExtrudeResult,
    sewn: &ExactBRepSewingResult,
) -> Result<OpenShellLineage, Error> {
    let [original, tool] = sewn.input_maps.as_slice() else {
        return Err(Error::InvalidTopology("缝合缺少原来源证书"));
    };
    let mut preserved = BTreeMap::new();
    use DirectBodyElementKind::*;
    let mut put = |kind, at, id: &str| -> Result<(), Error> {
        if let Some(previous) = preserved.insert((kind, at), id.into())
            && previous != id
        {
            return Err(Error::InvalidTopology(
                "多个原稳定身份焊为同一结果，不能猜选身份",
            ));
        }
        Ok(())
    };
    for (old, new) in &original.vertices {
        put(Vertex, new.0, &source.vertices[old.0].id)?;
    }
    for (old, new) in &original.edges {
        put(Edge, new.target.0, &source.edges[old.0].id)?;
    }
    for (old, new) in &original.loops {
        put(Loop, new.0, &source.loops[old.0].id)?;
    }
    for (old, new) in &original.faces {
        put(Face, new.0, &source.faces[old.0].id)?;
    }
    for edge in &extruded.edges {
        let location = decoded
            .index
            .get(&edge.source_name)
            .filter(|at| at.kind == Edge)
            .ok_or(Error::InvalidTopology("挤出边缺原稳定身份"))?;
        let target = tool
            .edges
            .get(&edge.base_edge)
            .ok_or(Error::InvalidTopology("base共享边缺缝合证书"))?;
        put(Edge, target.target.0, &source.edges[location.index].id)?;
        let old_vertex = prepared
            .start_vertices
            .get(&edge.source_name)
            .ok_or(Error::InvalidTopology("base端点缺来源证书"))?;
        let target = tool
            .vertices
            .get(&edge.base_start_vertex)
            .ok_or(Error::InvalidTopology("base端点缺缝合证书"))?;
        put(Vertex, target.0, old_vertex)?;
    }
    put(Shell, 0, &source.shells[0].id)?;
    let top = extruded
        .regions
        .first()
        .ok_or(Error::InvalidTopology("挤出顶盖缺来源"))?
        .top_face;
    let primary = unique(&tool.faces, top)?;
    let loops = extruded
        .loops
        .iter()
        .map(|item| {
            Ok((
                item.source_name.clone(),
                unique(&tool.loops, item.top_loop)?,
            ))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok((preserved, primary, loops))
}

fn unique<T: Copy + Eq>(map: &[(T, T)], source: T) -> Result<T, Error> {
    let mut matches = map
        .iter()
        .filter(|(old, _)| *old == source)
        .map(|(_, new)| *new);
    let result = matches
        .next()
        .ok_or(Error::InvalidTopology("所需拓扑未参与缝合"))?;
    if matches.next().is_some() {
        return Err(Error::InvalidTopology("缝合来源存在多个结果，不能任意选取"));
    }
    Ok(result)
}

/// 只有原typed lineage且位置字段位未变的Vertex才能恢复原作者精度。
/// 不更改公共sew焊接预算，也不把移动点强行恢复或坐标搜索成原身份。
pub(super) fn restore_unchanged_vertex_precision(
    source: &DirectBodySource,
    decoded: &DecodedDirectBody,
    topology: &mut rcmg_topo::BRepTopology,
    preserved: &identity::Preserved,
) -> Result<(), Error> {
    for (&(kind, target), id) in preserved {
        if kind != DirectBodyElementKind::Vertex {
            continue;
        }
        let old = index::locate(&decoded.index, id, DirectBodyElementKind::Vertex)?;
        let old = &source.vertices[old];
        let vertex = topology
            .vertices
            .get_mut(target)
            .ok_or(Error::InvalidTopology("缝合Vertex来源映射越界"))?;
        if [vertex.point.x, vertex.point.y, vertex.point.z].map(f32::to_bits)
            == old.position.map(f32::to_bits)
        {
            vertex.tolerance = old.tolerance;
        }
    }
    Ok(())
}
