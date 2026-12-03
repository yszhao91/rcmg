//! 原稠密边重连、EdgeUse出现改写与端点方向。
use super::*;
pub(in crate::exact_prismatic_fillet_feature) fn retarget_line_edge(
    topology: &mut BRepTopology,
    edge_id: EdgeId,
    old_vertex: VertexId,
    new_vertex: VertexId,
) -> Result<(), ExactFeatureError> {
    let edge = topology
        .edges
        .get_mut(edge_id.0)
        .ok_or(ExactFeatureError::InvalidInput)?;
    if !matches!(edge.curve, CurveGeometry::Line { .. }) {
        return Err(kernel("FILLET_END_NON_LINEAR", "圆角端部边界必须为直线"));
    }
    if edge.start_vertex == old_vertex {
        edge.start_vertex = new_vertex;
    } else if edge.end_vertex == old_vertex {
        edge.end_vertex = new_vertex;
    } else {
        return Err(kernel("FILLET_END_BOUNDARY", "圆角端部边界不包含目标顶点"));
    }
    let (start_vertex, end_vertex, range) =
        (edge.start_vertex, edge.end_vertex, edge.parameter_range);
    let start_point = topology.vertices[start_vertex.0].point;
    let end_point = topology.vertices[end_vertex.0].point;
    let span = range.1 - range.0;
    if span.abs() <= f32::EPSILON {
        return Err(kernel("FILLET_END_PARAMETER", "圆角端部直线参数范围退化"));
    }
    let direction = (end_point - start_point) / span;
    let support_start = start_point - direction * range.0;
    topology.edges[edge_id.0].curve = CurveGeometry::Line {
        start: support_start,
        end: support_start + direction,
    };
    Ok(())
}

pub(in crate::exact_prismatic_fillet_feature) fn add_line(
    topology: &mut BRepTopology,
    start: VertexId,
    end: VertexId,
) -> EdgeId {
    topology.add_edge(
        start,
        end,
        CurveGeometry::Line {
            start: topology.vertices[start.0].point,
            end: topology.vertices[end.0].point,
        },
        (0.0, 1.0),
    )
}

pub(in crate::exact_prismatic_fillet_feature) fn rewrite_line(
    topology: &mut BRepTopology,
    edge_id: EdgeId,
    start: VertexId,
    end: VertexId,
) {
    let edge = &mut topology.edges[edge_id.0];
    edge.start_vertex = start;
    edge.end_vertex = end;
    edge.curve = CurveGeometry::Line {
        start: topology.vertices[start.0].point,
        end: topology.vertices[end.0].point,
    };
    edge.parameter_range = (0.0, 1.0);
}

pub(in crate::exact_prismatic_fillet_feature) fn replace_face_edge(
    topology: &mut BRepTopology,
    face_id: FaceId,
    old_edge: EdgeId,
    new_edge: EdgeId,
) -> Result<(), ExactFeatureError> {
    let mut replaced = 0;
    for loop_id in face_loops(topology, face_id) {
        for occurrence in &mut topology.loops[loop_id.0].edges {
            if occurrence.edge_id == old_edge {
                occurrence.edge_id = new_edge;
                replaced += 1;
            }
        }
    }
    if replaced == 1 {
        Ok(())
    } else {
        Err(kernel(
            "FILLET_SIDE_TOPOLOGY",
            "圆角边在局部侧面中必须恰好出现一次",
        ))
    }
}

pub(in crate::exact_prismatic_fillet_feature) fn insert_end_arc(
    topology: &mut BRepTopology,
    face_id: FaceId,
    boundary_edges: [EdgeId; 2],
    arc_edge: EdgeId,
) -> Result<(), ExactFeatureError> {
    let arc = &topology.edges[arc_edge.0];
    let arc_vertices = (arc.start_vertex, arc.end_vertex);
    for loop_id in face_loops(topology, face_id) {
        let loop_edges = &topology.loops[loop_id.0].edges;
        for index in 0..loop_edges.len() {
            let next = (index + 1) % loop_edges.len();
            let current = loop_edges[index];
            let following = loop_edges[next];
            if !boundary_edges.contains(&current.edge_id)
                || !boundary_edges.contains(&following.edge_id)
                || current.edge_id == following.edge_id
            {
                continue;
            }
            let current_end = oriented_end(topology, current);
            let following_start = oriented_start(topology, following);
            let orientation = if current_end == arc_vertices.0 && following_start == arc_vertices.1
            {
                EdgeOrientation::Forward
            } else if current_end == arc_vertices.1 && following_start == arc_vertices.0 {
                EdgeOrientation::Reversed
            } else {
                continue;
            };
            let insertion = index + 1;
            topology.loops[loop_id.0].edges.insert(
                insertion,
                OrientedEdge {
                    edge_id: arc_edge,
                    orientation,
                },
            );
            topology.loops[loop_id.0].edges.rotate_left(insertion);
            return Ok(());
        }
    }
    Err(kernel(
        "FILLET_END_LOOP",
        "圆角端面边界无法插入局部连接圆弧",
    ))
}

fn oriented_start(topology: &BRepTopology, occurrence: OrientedEdge) -> VertexId {
    let edge = &topology.edges[occurrence.edge_id.0];
    match occurrence.orientation {
        EdgeOrientation::Forward => edge.start_vertex,
        EdgeOrientation::Reversed => edge.end_vertex,
    }
}

fn oriented_end(topology: &BRepTopology, occurrence: OrientedEdge) -> VertexId {
    let edge = &topology.edges[occurrence.edge_id.0];
    match occurrence.orientation {
        EdgeOrientation::Forward => edge.end_vertex,
        EdgeOrientation::Reversed => edge.start_vertex,
    }
}
