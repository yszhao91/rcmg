use alloc::string::String;

use rcmg_core::XYZ;
use rcmg_topo::{EdgeId, FaceId};

use super::mapped_record;
use crate::{
    ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine, IntersectionFaceRef,
    IntersectionOperand, MaterializedIntersectionEdge,
};

#[test]
fn child_graph_range_reuses_parent_materialization_without_curve_type_guessing() {
    let source = face(IntersectionOperand::Target, 2);
    let tool = face(IntersectionOperand::Tool(0), 4);
    let curve = ExactIntersectionCurve3::Line(ExactLine {
        origin: XYZ::ZERO,
        direction: XYZ::new(10.0, 0.0, 0.0),
    });
    let mut authority = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let authority_id = authority
        .add_segment(
            curve.clone(),
            (0.0, 1.0),
            source,
            tool,
            String::from("仅满足图校验且不得参与映射匹配"),
        )
        .expect("权威父边应有效");
    let parent = &authority.edges[authority_id.0];
    let mapping = MaterializedIntersectionEdge::new(
        parent,
        (0.0, 1.0),
        EdgeId(7),
        (2.0, 6.0),
        false,
        source,
        FaceId(9),
    );
    let mut refined = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let child_id = refined
        .add_segment_with_lineage(
            curve,
            (0.25, 0.75),
            source,
            tool,
            String::from("与父边名称不同以证明名称不参与匹配"),
            parent.strand_id,
            parent.parent_edge,
        )
        .expect("父谱系子边应有效");

    let record = mapped_record(
        &refined.edges[child_id.0],
        &mapping,
        (2.0, 6.0),
        FaceId(10),
        1.0e-6,
    )
    .expect("子图区间应由父物化映射直接恢复");

    assert_eq!(record.graph_subrange, (0.25, 0.75));
    assert_eq!(record.brep_subrange, (3.0, 5.0));
    assert_eq!(record.parent_edge, parent.parent_edge);
    assert_eq!(record.strand_id, parent.strand_id);
}

#[test]
fn child_graph_range_preserves_reversed_parent_correspondence() {
    let source = face(IntersectionOperand::Target, 2);
    let tool = face(IntersectionOperand::Tool(0), 4);
    let curve = ExactIntersectionCurve3::Line(ExactLine {
        origin: XYZ::ZERO,
        direction: XYZ::new(10.0, 0.0, 0.0),
    });
    let mut graph = ExactIntersectionGraph::new(1.0e-6).expect("图容差应有效");
    let edge_id = graph
        .add_segment(
            curve,
            (0.0, 1.0),
            source,
            tool,
            String::from("反向映射测试"),
        )
        .expect("图边应有效");
    let edge = &graph.edges[edge_id.0];
    let mapping = MaterializedIntersectionEdge::new(
        edge,
        edge.parameter_range,
        EdgeId(7),
        (2.0, 6.0),
        true,
        source,
        FaceId(9),
    );

    let record = mapped_record(edge, &mapping, (2.0, 6.0), FaceId(10), 1.0e-6)
        .expect("反向父映射应恢复为反向复用记录");

    assert!(record.reversed);
    assert_eq!(record.brep_subrange, (2.0, 6.0));
    assert_eq!(record.brep_parameter_from_graph(0.0), Some(6.0));
    assert_eq!(record.brep_parameter_from_graph(1.0), Some(2.0));
}

fn face(operand: IntersectionOperand, index: usize) -> IntersectionFaceRef {
    IntersectionFaceRef {
        operand,
        face_id: FaceId(index),
    }
}
