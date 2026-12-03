//! Direct仅投影原Extrude来源到中性缝合对应；不按位置搜索身份或复制缝合算法。
use super::*;
use crate::exact_brep_sewing::{
    BRepSewingSeams, ExactBRepSewingResult, sew_brep_faces, sew_brep_faces_with_boundary,
};
use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
};
use rcmg_topo::{EdgeId, VertexId};

pub(super) fn run<P: rcmg_mesh::PolygonBoundaryPolicy>(
    inputs: &[ExactBRepSewingInput<'_>],
    options: ExactBRepSewingOptions,
    decoded: &DecodedDirectBody,
    prepared: &profile::PreparedFace,
    extruded: &crate::ExactExtrudeResult,
) -> Result<ExactBRepSewingResult, Error> {
    if !P::CERTIFIED_F32 {
        return sew_brep_faces(inputs, options).map_err(|e| Error::Sewing(Box::new(e)));
    }
    let [original, tool] = inputs else {
        return Err(Error::InvalidTopology("开放推拉缺少两个明确缝合输入"));
    };
    let mut old_edges = BTreeSet::new();
    let mut old_vertices = BTreeSet::new();
    // 仅投参与原面成员；原外边界仅由tool持有的base继续走现有lineage，不造旁路锚点。
    for face in &original.faces {
        let face = &original.topology.faces[face.0];
        for ring in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            for usage in &original.topology.loops[ring.0].edges {
                old_edges.insert(usage.edge_id);
                let edge = &original.topology.edges[usage.edge_id.0];
                old_vertices.extend([edge.start_vertex, edge.end_vertex]);
            }
        }
    }
    let mut vertices = BTreeMap::new();
    let mut edges = Vec::new();
    for edge in &extruded.edges {
        let old = decoded
            .index
            .get(&edge.source_name)
            .filter(|entry| entry.kind == DirectBodyElementKind::Edge)
            .ok_or(Error::InvalidTopology("挤出base缺原Edge来源"))?;
        let old_id = EdgeId(old.index);
        let old = &original.topology.edges[old_id.0];
        let start_name = prepared
            .start_vertices
            .get(&edge.source_name)
            .ok_or(Error::InvalidTopology("挤出base起点缺原Vertex来源"))?;
        let start = decoded
            .index
            .get(start_name)
            .filter(|entry| entry.kind == DirectBodyElementKind::Vertex)
            .ok_or(Error::InvalidTopology("挤出base起点来源不是Vertex"))?;
        let start = VertexId(start.index);
        let end = if start == old.start_vertex {
            old.end_vertex
        } else if start == old.end_vertex {
            old.start_vertex
        } else {
            return Err(Error::InvalidTopology("挤出起点来源不在原Edge两端"));
        };
        let base = &tool.topology.edges[edge.base_edge.0];
        let (base_end, same_direction) = if base.start_vertex == edge.base_start_vertex {
            (base.end_vertex, start == old.start_vertex)
        } else if base.end_vertex == edge.base_start_vertex {
            (base.start_vertex, end == old.start_vertex)
        } else {
            return Err(Error::InvalidTopology("挤出base来源起点不属于base Edge"));
        };
        for (new, old) in [(edge.base_start_vertex, start), (base_end, end)] {
            if old_vertices.contains(&old)
                && vertices
                    .insert(new, old)
                    .is_some_and(|previous| previous != old)
            {
                return Err(Error::InvalidTopology("一个挤出base Vertex对应多个原身份"));
            }
        }
        if old_edges.contains(&old_id) {
            edges.push(((1, edge.base_edge), (0, old_id), same_direction));
        }
    }
    let seams = BRepSewingSeams {
        vertices: vertices
            .into_iter()
            .map(|(new, old)| ((1, new), (0, old)))
            .collect(),
        edges,
    };
    sew_brep_faces_with_boundary::<P>(inputs, options, &seams)
        .map_err(|e| Error::Sewing(Box::new(e)))
}
