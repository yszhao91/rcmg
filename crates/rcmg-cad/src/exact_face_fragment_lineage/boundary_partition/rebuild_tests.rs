use rcmg_core::XYZ;
use rcmg_topo::FaceId;

use super::rebuild_graph;
use crate::{
    ExactCircle3, ExactIntersectionCurve3, ExactIntersectionGraph, IntersectionFaceRef,
    IntersectionOperand,
};

#[test]
fn graph_split_preserves_a_geometrically_significant_small_parameter_interval() {
    let tolerance = 1.0e-3;
    let mut graph = ExactIntersectionGraph::new(tolerance).expect("图容差应有效");
    let first_face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    };
    let second_face = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(0),
    };
    let source = String::from("small-parameter-large-radius");
    let edge = graph
        .add_segment(
            ExactIntersectionCurve3::Circle(ExactCircle3 {
                center: XYZ::ZERO,
                normal: XYZ::new(0.0, 0.0, 1.0),
                radius: 100.0,
            }),
            (0.0, 0.01),
            first_face,
            second_face,
            source.clone(),
        )
        .expect("原始圆弧应有效");
    let parent = graph.edges[edge.0].parent_edge;
    let strand = graph.edges[edge.0].strand_id;
    let mut cuts = vec![vec![5.0e-4]];

    let rebuilt = rebuild_graph(&graph, &mut cuts).expect("几何有效的短参数子弧必须保留");

    assert_eq!(rebuilt.edges.len(), 2);
    assert_eq!(rebuilt.edges[0].parameter_range, (0.0, 5.0e-4));
    assert_eq!(rebuilt.edges[1].parameter_range, (5.0e-4, 0.01));
    assert!(rebuilt.edges.iter().all(|child| {
        child.source_name == source && child.parent_edge == parent && child.strand_id == strand
    }));
}
