//! 相邻圆角选择边的角点网络分析。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId, VertexId};

use crate::ExactFeatureError;

use super::{adjacent_faces, kernel};

/// 当前可判定的角点补片类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CornerPatchKind {
    /// 两条选择边共点；使用有理三角 G1 setback 过渡。
    TwoEdgeG1Setback,
    /// 三条选择边构成闭合凸三面角，可使用 rolling-ball 球面补片。
    TrihedralRollingBall,
}

/// 一个共享顶点及其选择边、支撑面关联。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CornerNode {
    pub(super) vertex: VertexId,
    pub(super) edges: Vec<EdgeId>,
    pub(super) support_faces: Vec<FaceId>,
    pub(super) kind: CornerPatchKind,
    /// 两边 setback 用于闭合角部的唯一未选直边。
    pub(super) closure_edge: Option<EdgeId>,
}

/// 选择边形成的角点网络。分析阶段不修改输入拓扑。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct CornerNetwork {
    pub(super) nodes: Vec<CornerNode>,
}

impl CornerNetwork {
    /// 分析共享顶点度数，并验证三边节点具有完整的三面角关联。
    pub(super) fn analyze(
        topology: &BRepTopology,
        selected: &[EdgeId],
    ) -> Result<Self, ExactFeatureError> {
        let mut incidences = Vec::<(VertexId, Vec<EdgeId>)>::new();
        for &edge_id in selected {
            let edge = topology
                .edges
                .get(edge_id.0)
                .ok_or(ExactFeatureError::InvalidInput)?;
            for vertex in [edge.start_vertex, edge.end_vertex] {
                if let Some((_, edges)) = incidences.iter_mut().find(|item| item.0 == vertex) {
                    edges.push(edge_id);
                } else {
                    incidences.push((vertex, alloc::vec![edge_id]));
                }
            }
        }
        let mut nodes = Vec::new();
        for (vertex, mut edges) in incidences {
            edges.sort_by_key(|edge| edge.0);
            edges.dedup();
            if edges.len() < 2 {
                continue;
            }
            let kind = match edges.len() {
                2 => CornerPatchKind::TwoEdgeG1Setback,
                3 => CornerPatchKind::TrihedralRollingBall,
                _ => {
                    return Err(kernel(
                        "FILLET_CORNER_VALENCE",
                        "圆角角点选择度数超过三，当前无法构造确定的流形补片",
                    ));
                }
            };
            let support_faces = support_faces(topology, &edges)?;
            let closure_edge = match kind {
                CornerPatchKind::TwoEdgeG1Setback => {
                    Some(validate_two_edge(topology, vertex, &edges, &support_faces)?)
                }
                CornerPatchKind::TrihedralRollingBall => {
                    validate_trihedral(topology, vertex, &edges, &support_faces)?;
                    None
                }
            };
            nodes.push(CornerNode {
                vertex,
                edges,
                support_faces,
                kind,
                closure_edge,
            });
        }
        nodes.sort_by_key(|node| node.vertex.0);
        Ok(Self { nodes })
    }

    pub(super) fn has_corners(&self) -> bool {
        !self.nodes.is_empty()
    }
}

fn validate_two_edge(
    topology: &BRepTopology,
    vertex: VertexId,
    edges: &[EdgeId],
    support_faces: &[FaceId],
) -> Result<EdgeId, ExactFeatureError> {
    let mut incident = topology
        .edges
        .iter()
        .filter(|edge| edge.start_vertex == vertex || edge.end_vertex == vertex)
        .map(|edge| edge.id)
        .collect::<Vec<_>>();
    incident.sort_by_key(|edge| edge.0);
    incident.dedup();
    if incident.len() != 3 || support_faces.len() != 3 {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_TOPOLOGY",
            "两边 setback 必须位于三条流形边和三张支撑面的完整三面角",
        ));
    }
    let closure = incident
        .into_iter()
        .find(|edge| !edges.contains(edge))
        .ok_or_else(|| {
            kernel(
                "FILLET_CORNER_SETBACK_EDGE",
                "两边 setback 缺少唯一未选闭合边",
            )
        })?;
    if !matches!(topology.edges[closure.0].curve, CurveGeometry::Line { .. }) {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_EDGE",
            "两边 setback 的未选闭合边必须是直线",
        ));
    }
    let first_faces = adjacent_faces(topology, edges[0]);
    let second_faces = adjacent_faces(topology, edges[1]);
    let common = first_faces
        .iter()
        .copied()
        .filter(|face| second_faces.contains(face))
        .collect::<Vec<_>>();
    if common.len() != 1 {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_INCIDENCE",
            "两条 setback 选择边必须恰好共享一张支撑面",
        ));
    }
    let mut outer_faces = support_faces
        .iter()
        .copied()
        .filter(|face| *face != common[0])
        .collect::<Vec<_>>();
    let mut closure_faces = adjacent_faces(topology, closure);
    outer_faces.sort_by_key(|face| face.0);
    closure_faces.sort_by_key(|face| face.0);
    if outer_faces.len() != 2 || closure_faces != outer_faces {
        return Err(kernel(
            "FILLET_CORNER_SETBACK_INCIDENCE",
            "未选闭合边必须恰好连接两张非共享支撑面",
        ));
    }
    Ok(closure)
}

fn support_faces(
    topology: &BRepTopology,
    edges: &[EdgeId],
) -> Result<Vec<FaceId>, ExactFeatureError> {
    let mut faces = Vec::new();
    for &edge in edges {
        let adjacent = adjacent_faces(topology, edge);
        if adjacent.len() != 2 {
            return Err(kernel(
                "FILLET_CORNER_NON_MANIFOLD",
                "角点网络中的每条选择边必须恰好邻接两张面",
            ));
        }
        faces.extend(adjacent);
    }
    faces.sort_by_key(|face| face.0);
    faces.dedup();
    Ok(faces)
}

fn validate_trihedral(
    topology: &BRepTopology,
    vertex: VertexId,
    edges: &[EdgeId],
    support_faces: &[FaceId],
) -> Result<(), ExactFeatureError> {
    let incident_edge_count = topology
        .edges
        .iter()
        .filter(|edge| edge.start_vertex == vertex || edge.end_vertex == vertex)
        .count();
    if incident_edge_count != 3 || support_faces.len() != 3 {
        return Err(kernel(
            "FILLET_CORNER_TRIHEDRAL_TOPOLOGY",
            "三边 rolling-ball 角点必须是三条流形边和三张支撑面的完整三面角",
        ));
    }
    if support_faces.iter().any(|face| {
        edges
            .iter()
            .filter(|edge| adjacent_faces(topology, **edge).contains(face))
            .count()
            != 2
    }) {
        return Err(kernel(
            "FILLET_CORNER_TRIHEDRAL_INCIDENCE",
            "三面角的每张支撑面必须恰好包含两条选择边",
        ));
    }
    Ok(())
}
