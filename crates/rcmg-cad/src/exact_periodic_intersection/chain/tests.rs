//! 原四象限构图/反向闭链与真实缺口；只给元数据合同，不复制曲面求交。
use super::*;
use crate::{
    ExactIntersectionCurve3, IntersectionFaceRef, IntersectionOperand, IntersectionParentEdgeId,
    IntersectionStrandId,
};
use rcmg_core::XYZ;
use rcmg_topo::FaceId;
fn quarters() -> (ExactIntersectionGraph, FaceIntersectionChain) {
    let mut graph = ExactIntersectionGraph::new(1e-5).unwrap();
    let face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    };
    let other = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(0),
    };
    let curve = ExactIntersectionCurve3::Circle(ExactCircle3 {
        center: XYZ::new(0., 0., 1.25),
        normal: XYZ::new(0., 0., 1.),
        radius: 2.,
    });
    let ports = [
        0.,
        core::f32::consts::FRAC_PI_2,
        core::f32::consts::PI,
        3. * core::f32::consts::FRAC_PI_2,
        core::f32::consts::TAU,
    ];
    let ids = ports
        .windows(2)
        .map(|p| {
            graph
                .add_segment(
                    curve.clone(),
                    (p[0], p[1]),
                    face,
                    other,
                    "quarter-chain".into(),
                )
                .unwrap()
        })
        .collect::<Vec<_>>();
    // 单元夹具显式声明同一原parent/strand；实际生产覆盖由原circle closed_pull公共门承担。
    for edge in &mut graph.edges {
        edge.parent_edge = IntersectionParentEdgeId(0);
        edge.strand_id = IntersectionStrandId(0);
    }
    graph.validate().unwrap();
    let chain = crate::build_face_intersection_chain(&graph, face, &ids).unwrap();
    (graph, chain)
}
#[test]
fn complete_native_circle_chain_recognizes_each_cyclic_start_and_reverse_without_graph_mutation() {
    let (graph, chain) = quarters();
    let original = graph.clone();
    for reverse in [false, true] {
        let mut chain = chain.clone();
        if reverse {
            chain.ordered_edges.reverse();
            for row in &mut chain.ordered_edges {
                row.forward = !row.forward;
            }
        }
        for _ in 0..4 {
            let prepared = prepare(&graph, &chain).unwrap().unwrap();
            assert!(!prepared.single);
            assert_eq!(prepared.edges.len(), 4);
            assert_eq!(
                prepared.range,
                if reverse {
                    (core::f32::consts::TAU, 0.)
                } else {
                    (0., core::f32::consts::TAU)
                }
            );
            let edge = &graph.edges[prepared.edges[0].edge_id.0];
            assert_eq!(
                prepared.first,
                if prepared.edges[0].forward {
                    edge.start
                } else {
                    edge.end
                }
            );
            chain.ordered_edges.rotate_left(1);
        }
    }
    assert_eq!(graph, original);
}
#[test]
fn partial_mixed_lineage_native_gap_and_duplicate_cannot_become_periodic_open_cut() {
    for mode in 0..5 {
        let (mut graph, mut chain) = quarters();
        match mode {
            0 => {
                chain.ordered_edges.pop();
            }
            1 => graph.edges[1].parent_edge = IntersectionParentEdgeId(1),
            2 => graph.edges[1].strand_id = IntersectionStrandId(1),
            3 => graph.edges[1].parameter_range.0 = graph.edges[1].parameter_range.0.next_up(),
            _ => chain.ordered_edges.push(chain.ordered_edges[0]),
        }
        assert!(
            !prepare(&graph, &chain).is_ok_and(|v| v.is_some()),
            "mode {mode}"
        );
    }
}
