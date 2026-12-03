use alloc::{string::String, vec::Vec};

use rcmg_core::XYZ;
use rcmg_topo::FaceId;

use super::pair_high_degree_incident_edges;
use crate::{
    ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine, IntersectionFaceRef,
    IntersectionOperand,
};

#[test]
fn counterpart_identity_then_residual_pair_resolves_coincident_corner() {
    let local = face(IntersectionOperand::Target, 0);
    let (graph, edges) = graph_with_rays(local, &[0, 0, 1, 2], corner_rays());

    let pairs = pair_high_degree_incident_edges(&graph, local, graph.edges[edges[0].0].start, &edges)
        .expect("同对侧面和剩余边应形成两条确定链");

    assert_eq!(pairs, vec![(edges[0], edges[1]), (edges[2], edges[3])]);
}

#[test]
fn tangent_continuity_resolves_four_way_crossing() {
    let local = face(IntersectionOperand::Target, 0);
    let rays = [
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(-1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, -1.0, 0.0),
    ];
    let (graph, edges) = graph_with_rays(local, &[0, 1, 2, 3], rays);

    let pairs = pair_high_degree_incident_edges(&graph, local, graph.edges[edges[0].0].start, &edges)
        .expect("四向交叉应按相反切向形成两条连续链");

    assert_eq!(pairs, vec![(edges[0], edges[1]), (edges[2], edges[3])]);
}

#[test]
fn tangent_continuity_resolves_multi_edge_stable_strand() {
    let local = face(IntersectionOperand::Target, 0);
    let rays = [
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(-1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, -1.0, 0.0),
    ];
    let (mut graph, edges) = graph_with_rays(local, &[0, 1, 2, 3], rays);
    let stable_strand = graph.edges[edges[0].0].strand_id;
    for edge in &edges {
        graph.edges[edge.0].strand_id = stable_strand;
    }

    let pairs = pair_high_degree_incident_edges(&graph, local, graph.edges[edges[0].0].start, &edges)
        .expect("容差节点上的多边稳定 strand 应继续使用确定性切向配对");

    assert_eq!(pairs, vec![(edges[0], edges[1]), (edges[2], edges[3])]);
}

#[test]
fn stable_strand_can_share_node_with_open_chain_endpoint() {
    let local = face(IntersectionOperand::Target, 0);
    let (mut graph, edges) = graph_with_rays(local, &[0, 1, 2, 3], corner_rays());
    graph.edges[edges[1].0].strand_id = graph.edges[edges[0].0].strand_id;

    let pairs = pair_high_degree_incident_edges(
        &graph,
        local,
        graph.edges[edges[0].0].start,
        &edges[..3],
    )
    .expect("贯穿 strand 与开放链端点应保持各自拓扑语义");

    assert_eq!(pairs, vec![(edges[0], edges[1])]);
}

fn graph_with_rays(
    local: IntersectionFaceRef,
    counterpart_faces: &[usize],
    rays: [XYZ<f32>; 4],
) -> (ExactIntersectionGraph, Vec<crate::IntersectionEdgeId>) {
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let edges = rays
        .into_iter()
        .zip(counterpart_faces)
        .map(|(direction, counterpart)| {
            graph
                .add_segment(
                    ExactIntersectionCurve3::Line(ExactLine {
                        origin: XYZ::ZERO,
                        direction,
                    }),
                    (0.0, 1.0),
                    local,
                    face(IntersectionOperand::Tool(0), *counterpart),
                    String::from("高阶节点配对测试"),
                )
                .expect("交线边应有效")
        })
        .collect();
    (graph, edges)
}

fn corner_rays() -> [XYZ<f32>; 4] {
    [
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(-1.0, 0.0, 0.0),
        XYZ::new(0.0, -1.0, 0.0),
    ]
}

fn face(operand: IntersectionOperand, index: usize) -> IntersectionFaceRef {
    IntersectionFaceRef {
        operand,
        face_id: FaceId(index),
    }
}
