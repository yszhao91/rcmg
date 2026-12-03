//! 原局部端邻域与共享面方向；不构造曲线。
use super::*;
pub(in crate::exact_prismatic_fillet_feature) fn opposite_face_orientation(
    topology: &BRepTopology,
    support_face: FaceId,
    shared_edge: EdgeId,
) -> Result<FaceOrientation, ExactFeatureError> {
    let face = &topology.faces[support_face.0];
    let occurrences = face_loops(topology, support_face)
        .into_iter()
        .flat_map(|loop_id| topology.loops[loop_id.0].edges.iter())
        .filter(|occurrence| occurrence.edge_id == shared_edge)
        .collect::<Vec<_>>();
    if occurrences.len() != 1 {
        return Err(kernel(
            "FILLET_SIDE_TOPOLOGY",
            "圆角支撑面必须恰好包含一次共享切向边",
        ));
    }
    let support_effective_forward = matches!(
        (face.orientation, occurrences[0].orientation),
        (FaceOrientation::Forward, EdgeOrientation::Forward)
            | (FaceOrientation::Reversed, EdgeOrientation::Reversed)
    );
    Ok(if support_effective_forward {
        FaceOrientation::Reversed
    } else {
        FaceOrientation::Forward
    })
}

pub(in crate::exact_prismatic_fillet_feature) fn end_neighborhood(
    topology: &BRepTopology,
    selected_edge: EdgeId,
    side_faces: &[FaceId],
    vertex: VertexId,
    axis: XYZ<f32>,
    tolerance: f32,
) -> Result<EndNeighborhood, ExactFeatureError> {
    let end_faces = topology
        .faces
        .iter()
        .filter(|face| {
            !side_faces.contains(&face.id) && face_contains_vertex(topology, face.id, vertex)
        })
        .map(|face| face.id)
        .collect::<Vec<_>>();
    if end_faces.len() != 1 {
        return Err(kernel(
            "FILLET_END_TOPOLOGY",
            "圆角要求每个边端点只有一个局部端面",
        ));
    }
    let end_face = end_faces[0];
    let plane = exact_face_plane(topology, end_face, tolerance)?;
    if plane.normal.dot(axis).abs() <= tolerance {
        return Err(kernel(
            "FILLET_END_TOPOLOGY",
            "圆角局部端面不得平行于所选边轴",
        ));
    }
    Ok(EndNeighborhood {
        face: end_face,
        boundary_edges: [
            shared_incident_edge(topology, side_faces[0], end_face, vertex, selected_edge)?,
            shared_incident_edge(topology, side_faces[1], end_face, vertex, selected_edge)?,
        ],
    })
}

fn shared_incident_edge(
    topology: &BRepTopology,
    first_face: FaceId,
    second_face: FaceId,
    vertex: VertexId,
    excluded: EdgeId,
) -> Result<EdgeId, ExactFeatureError> {
    let mut candidates = face_loops(topology, first_face)
        .into_iter()
        .flat_map(|loop_id| topology.loops[loop_id.0].edges.iter())
        .map(|item| item.edge_id)
        .filter(|edge_id| *edge_id != excluded)
        .filter(|edge_id| {
            let edge = &topology.edges[edge_id.0];
            edge.start_vertex == vertex || edge.end_vertex == vertex
        })
        .filter(|edge_id| {
            face_loops(topology, second_face)
                .into_iter()
                .any(|loop_id| {
                    topology.loops[loop_id.0]
                        .edges
                        .iter()
                        .any(|item| item.edge_id == *edge_id)
                })
        })
        .collect::<Vec<_>>();
    candidates.sort_by_key(|edge| edge.0);
    candidates.dedup();
    if candidates.len() == 1 {
        Ok(candidates[0])
    } else {
        Err(kernel(
            "FILLET_END_BOUNDARY",
            "圆角端点无法确定唯一局部侧面边界",
        ))
    }
}
