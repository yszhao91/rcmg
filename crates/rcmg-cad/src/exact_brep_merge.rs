//! 多实体 B-Rep 拓扑的安全追加与全层级 ID 重映射。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, LoopId, OrientedEdge, ShellId, VertexId};

/// 一次 B-Rep 追加产生的完整 ID 映射。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepAppendMap {
    /// 来源顶点到目标顶点。
    pub vertices: Vec<VertexId>,
    /// 来源边到目标边。
    pub edges: Vec<EdgeId>,
    /// 来源环到目标环。
    pub loops: Vec<LoopId>,
    /// 来源面到目标面。
    pub faces: Vec<FaceId>,
    /// 来源壳到目标壳。
    pub shells: Vec<ShellId>,
    /// 来源实体索引到目标实体索引。
    pub solids: Vec<usize>,
    /// 来源参数曲线关联到目标关联。
    pub pcurves: Vec<usize>,
}

/// 把完整来源拓扑追加到目标拓扑，并返回每一层的稳定重映射。
pub fn append_brep(target: &mut BRepTopology, source: &BRepTopology) -> BRepAppendMap {
    let vertices = source
        .vertices
        .iter()
        .map(|vertex| {
            let id = target.add_vertex(vertex.point);
            target.vertices[id.0].tolerance = vertex.tolerance;
            id
        })
        .collect::<Vec<_>>();
    let edges = source
        .edges
        .iter()
        .map(|edge| {
            let id = target.add_edge(
                vertices[edge.start_vertex.0],
                vertices[edge.end_vertex.0],
                edge.curve.clone(),
                edge.parameter_range,
            );
            target.edges[id.0].degenerate = edge.degenerate;
            id
        })
        .collect::<Vec<_>>();
    let loops = source
        .loops
        .iter()
        .map(|loop_item| {
            let id = target.add_loop(loop_item.is_outer);
            target.loops[id.0].edges = loop_item
                .edges
                .iter()
                .map(|edge| OrientedEdge {
                    edge_id: edges[edge.edge_id.0],
                    orientation: edge.orientation,
                })
                .collect();
            id
        })
        .collect::<Vec<_>>();
    let faces = source
        .faces
        .iter()
        .map(|face| {
            let id = target.add_face(face.surface.clone(), loops[face.outer_loop.0]);
            target.faces[id.0].inner_loops = face
                .inner_loops
                .iter()
                .map(|loop_id| loops[loop_id.0])
                .collect();
            target.faces[id.0].orientation = face.orientation;
            id
        })
        .collect::<Vec<_>>();
    let shells = source
        .shells
        .iter()
        .map(|shell| {
            let id = target.add_shell(shell.closed);
            target.shells[id.0].faces =
                shell.faces.iter().map(|face_id| faces[face_id.0]).collect();
            id
        })
        .collect::<Vec<_>>();
    let solids = source
        .solids
        .iter()
        .map(|solid| {
            let index = target.add_solid(shells[solid.outer_shell.0]);
            target.solids[index].inner_shells = solid
                .inner_shells
                .iter()
                .map(|shell_id| shells[shell_id.0])
                .collect();
            index
        })
        .collect();
    let pcurves = source
        .pcurves
        .iter()
        .map(|pcurve| {
            target.add_pcurve(rcmg_topo::BRepPCurve {
                face_id: faces[pcurve.face_id.0],
                loop_id: loops[pcurve.loop_id.0],
                edge_index: pcurve.edge_index,
                edge_id: edges[pcurve.edge_id.0],
                curve: pcurve.curve.clone(),
                parameter_range: pcurve.parameter_range,
            })
        })
        .collect();
    BRepAppendMap {
        vertices,
        edges,
        loops,
        faces,
        shells,
        solids,
        pcurves,
    }
}
