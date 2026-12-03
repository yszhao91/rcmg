//! 面面对重复发现同一交线时的幂等图插入契约。

use rcmg_cad::{
    ExactCircle3, ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine,
    IntersectionComponentKind, IntersectionFaceRef, IntersectionOperand,
};
use rcmg_core::XYZ;
use rcmg_topo::FaceId;

#[test]
fn reversed_duplicate_segment_reuses_existing_graph_edge() {
    let mut graph = ExactIntersectionGraph::new(1.0e-5).unwrap();
    let target = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(3),
    };
    let tool = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(7),
    };
    let curve = ExactIntersectionCurve3::Line(ExactLine {
        origin: XYZ::new(2.0, -4.0, 6.0),
        direction: XYZ::new(1.0, 0.0, 0.0),
    });
    let first = graph
        .add_segment(
            curve.clone(),
            (-5.0, 9.0),
            target,
            tool,
            String::from("first-discovery"),
        )
        .unwrap();
    let duplicate = graph
        .add_segment(
            curve,
            (9.0, -5.0),
            tool,
            target,
            String::from("second-discovery"),
        )
        .unwrap();

    assert_eq!(duplicate, first);
    assert_eq!(graph.edges.len(), 1);
    graph.validate().unwrap();
}

#[test]
fn circular_segments_across_parameter_seam_share_one_graph_node() {
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    let target = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(2),
    };
    let tool = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(1),
    };
    let circle = ExactIntersectionCurve3::Circle(ExactCircle3 {
        center: XYZ::ZERO,
        normal: XYZ::new(0.0, 0.0, 1.0),
        radius: 7.0,
    });
    let first = graph
        .add_segment(
            circle.clone(),
            (0.0, 1.0),
            target,
            tool,
            String::from("after-seam"),
        )
        .unwrap();
    let second = graph
        .add_segment(
            circle,
            (core::f32::consts::TAU - 1.0, core::f32::consts::TAU),
            target,
            tool,
            String::from("before-seam"),
        )
        .unwrap();

    assert_ne!(first, second);
    graph.validate().unwrap();
    let components = graph.components().unwrap();
    assert_eq!(components.len(), 1);
    assert_eq!(components[0].kind, IntersectionComponentKind::OpenChain);
    assert_eq!(components[0].edges.len(), 2);
}
