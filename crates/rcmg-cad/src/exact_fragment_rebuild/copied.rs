//! 原片段复制表及缝合typed映射组合；不按坐标找回身份。
use super::*;
/// 原片段元素到实际复制结果的候选映射；可能是多对一，须由上层核整行资格。
#[derive(Debug, Clone, Default)]
pub struct CopiedBooleanElements {
    /// 原顶点到结果顶点。
    pub vertices: Vec<(VertexId, VertexId)>,
    /// 原边到结果边。
    pub edges: Vec<(EdgeId, EdgeId)>,
    /// 原环到结果环。
    pub loops: Vec<(LoopId, LoopId)>,
}
impl CopiedBooleanElements {
    pub(super) fn sewn(self, map: &crate::exact_brep_sewing::BRepSewingInputMap) -> Self {
        Self {
            vertices: self
                .vertices
                .into_iter()
                .filter_map(|(old, mid)| map.vertices.get(&mid).map(|&new| (old, new)))
                .collect(),
            edges: self
                .edges
                .into_iter()
                .filter_map(|(old, mid)| {
                    map.edges
                        .get(&mid)
                        .filter(|new| new.same_parameter_direction)
                        .map(|new| (old, new.target))
                })
                .collect(),
            loops: self
                .loops
                .into_iter()
                .flat_map(|(old, mid)| {
                    map.loops
                        .iter()
                        .filter_map(move |&(from, to)| (from == mid).then_some((old, to)))
                })
                .collect(),
        }
    }
}
pub(super) fn copy_edge(
    source: &BRepTopology,
    result: &mut BRepTopology,
    old_edge_id: EdgeId,
    vertex_map: &mut [Option<VertexId>],
    edge_map: &mut [Option<EdgeId>],
) -> EdgeId {
    if let Some(edge_id) = edge_map[old_edge_id.0] {
        return edge_id;
    }
    let old_edge = &source.edges[old_edge_id.0];
    let start = copy_vertex(source, result, old_edge.start_vertex, vertex_map);
    let end = copy_vertex(source, result, old_edge.end_vertex, vertex_map);
    let edge_id = result.add_edge(start, end, old_edge.curve.clone(), old_edge.parameter_range);
    result.edges[edge_id.0].degenerate = old_edge.degenerate;
    edge_map[old_edge_id.0] = Some(edge_id);
    edge_id
}

fn copy_vertex(
    source: &BRepTopology,
    result: &mut BRepTopology,
    old_vertex_id: VertexId,
    vertex_map: &mut [Option<VertexId>],
) -> VertexId {
    if let Some(vertex_id) = vertex_map[old_vertex_id.0] {
        return vertex_id;
    }
    let old_vertex = &source.vertices[old_vertex_id.0];
    let vertex_id = result.add_vertex(old_vertex.point);
    result.vertices[vertex_id.0].tolerance = old_vertex.tolerance;
    vertex_map[old_vertex_id.0] = Some(vertex_id);
    vertex_id
}
