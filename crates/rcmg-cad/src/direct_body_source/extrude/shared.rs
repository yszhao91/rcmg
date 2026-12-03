//! 首次挤出仅按原ExactExtrude base谱系保身份；不按坐标搜索/焊接。
use super::super::{
    DecodedDirectBody, DirectBodySourceError as Error, identity, index, profile, types::*,
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
};
mod evolution;
pub(super) use evolution::retained_evolution;

/// base全部V/E/Loop/Face/Shell继续同一身份；requested只核工作域共有V不遗漏。
pub(super) fn retained_base_slots(
    previous: &DirectBodySource,
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    result: &mut crate::ExactExtrudeResult,
    requested: &[String],
) -> Result<identity::Preserved, Error> {
    let needed = requested
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let mut original_slots = BTreeMap::new();
    let mut preserved = identity::Preserved::new();
    for edge in &result.edges {
        let id = prepared
            .start_vertices
            .get(&edge.source_name)
            .ok_or(Error::InvalidTopology("base Vertex缺失原端点身份"))?;
        let old = index::locate(&decoded.index, id, DirectBodyElementKind::Vertex)?;
        if original_slots
            .insert(id.as_str(), edge.base_start_vertex.0)
            .is_some_and(|at| at != edge.base_start_vertex.0)
        {
            return Err(Error::SurfaceWorkSharedTopology);
        }
        let original = &previous.vertices[old];
        let output = result
            .topology
            .vertices
            .get_mut(edge.base_start_vertex.0)
            .ok_or(Error::InvalidTopology("base Vertex来源越界"))?;
        if [output.point.x, output.point.y, output.point.z].map(f32::to_bits)
            != original.position.map(f32::to_bits)
        {
            return Err(Error::SurfaceWorkSharedTopology);
        }
        // 点已由真实base来源逐位证明未变；恢复原Vertex精度，不改公共sew/源容差。
        output.tolerance = original.tolerance;
        insert(
            &mut preserved,
            DirectBodyElementKind::Vertex,
            edge.base_start_vertex.0,
            id,
        )?;
    }
    if needed.iter().any(|id| !original_slots.contains_key(*id)) {
        return Err(Error::SurfaceWorkSharedTopology);
    }
    // 曲线值属于独立Edge槽；预检base不得与top/竖边重槽，避免恢复原支撑改到其它输出。
    let base_edges = result
        .edges
        .iter()
        .map(|edge| edge.base_edge)
        .collect::<BTreeSet<_>>();
    let other_edges = result
        .edges
        .iter()
        .flat_map(|edge| core::iter::once(edge.top_edge).chain(edge.vertical_start_edge))
        .collect::<BTreeSet<_>>();
    if base_edges.len() != result.edges.len() || !base_edges.is_disjoint(&other_edges) {
        return Err(Error::SurfaceWorkSharedTopology);
    }
    for edge in &result.edges {
        let old_at = index::locate(
            &decoded.index,
            &edge.source_name,
            DirectBodyElementKind::Edge,
        )?;
        let old = &previous.edges[old_at];
        let output = result
            .topology
            .edges
            .get_mut(edge.base_edge.0)
            .ok_or(Error::InvalidTopology("base Edge来源越界"))?;
        // CanonicalEdgeDirection只把有向轮廓分离成原native升序边；两端必须仍对应原Vertex。
        if preserved.get(&(DirectBodyElementKind::Vertex, output.start_vertex.0))
            != Some(&old.start_vertex)
            || preserved.get(&(DirectBodyElementKind::Vertex, output.end_vertex.0))
                != Some(&old.end_vertex)
            || [output.parameter_range.0, output.parameter_range.1].map(f32::to_bits)
                != old.parameter_range.map(f32::to_bits)
        {
            return Err(Error::SurfaceWorkSharedTopology);
        }
        let original = &decoded.topology.edges[old_at];
        // 通用Extrude为轮廓闭合重建Line系数，f32甚至在[0,1]可变1ULP。
        // Direct作者已有真实base来源：只恢复该独占槽的原Curve/trim/标志，不能改原作者支撑。
        output.curve = original.curve.clone();
        output.parameter_range = original.parameter_range;
        output.degenerate = original.degenerate;
        insert(
            &mut preserved,
            DirectBodyElementKind::Edge,
            edge.base_edge.0,
            &old.id,
        )?;
    }
    for ring in &result.loops {
        index::locate(
            &decoded.index,
            &ring.source_name,
            DirectBodyElementKind::Loop,
        )?;
        insert(
            &mut preserved,
            DirectBodyElementKind::Loop,
            ring.base_loop.0,
            &ring.source_name,
        )?;
    }
    for region in &result.regions {
        index::locate(
            &decoded.index,
            &region.source_name,
            DirectBodyElementKind::Face,
        )?;
        insert(
            &mut preserved,
            DirectBodyElementKind::Face,
            region.base_face.0,
            &region.source_name,
        )?;
    }
    let ([shell], [region]) = (previous.shells.as_slice(), result.regions.as_slice()) else {
        return Err(Error::NotSingleOpenFace);
    };
    insert(
        &mut preserved,
        DirectBodyElementKind::Shell,
        region.shell.0,
        &shell.id,
    )?;
    Ok(preserved)
}

fn insert(
    preserved: &mut identity::Preserved,
    kind: DirectBodyElementKind,
    at: usize,
    id: &str,
) -> Result<(), Error> {
    if preserved
        .insert((kind, at), String::from(id))
        .is_some_and(|old| old != id)
    {
        return Err(Error::SurfaceWorkSharedTopology);
    }
    Ok(())
}
