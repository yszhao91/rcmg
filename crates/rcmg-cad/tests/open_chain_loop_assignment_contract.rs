//! 真实开放链→参数面孔归属合同；长度和容差采用夹具的本地参数域单位。
//! 仅验CAD公共规划入口，不将其冒充XDM鼠标交互或分裂事务验收。

#[path = "open_chain_loop_assignment_contract/support.rs"]
mod support;

use rcmg_cad::{ExactLoopAssignmentError, IntersectionEdgeId, IntersectionMaterializeOptions};
use rcmg_topo::{FaceId, LoopId, VertexId};
use support::{DISJOINT_HOLES, Fixture};

#[test]
fn open_diagonal_transfers_only_the_hole_on_its_second_face() {
    for reversed in [false, true] {
        let fixture = Fixture::new(DISJOINT_HOLES, reversed);
        let before = format!("{:?}", fixture.topology);
        let graph_before = fixture.graph.clone();
        // 64条原外边，端点v0/v32之间有32条；加解析对角线形成33段分隔环。
        assert_eq!(fixture.topology.loops[0].edges.len(), 64);
        assert_eq!(fixture.chain.ordered_edges.len(), 1);
        assert_eq!(
            fixture.plan(IntersectionMaterializeOptions::default()),
            Ok(vec![LoopId(if reversed { 2 } else { 1 })])
        );
        assert_eq!(format!("{:?}", fixture.topology), before);
        assert_eq!(fixture.graph, graph_before);
    }
}

#[test]
fn crossing_or_touching_separator_holes_remain_ambiguous() {
    for first_hole in [
        // 没有角点位于y=x，实际跨越分隔线：存在两侧样本。
        [[6.0, 5.0], [9.0, 8.0]],
        // 仅(8,8)触及分隔线，其余角点严格位于y<x。
        [[8.0, 6.0], [10.0, 8.0]],
    ] {
        let fixture = Fixture::new([first_hole, DISJOINT_HOLES[1]], false);
        let before = format!("{:?}", fixture.topology);
        let graph_before = fixture.graph.clone();
        assert_eq!(
            fixture.plan(IntersectionMaterializeOptions::default()),
            Err(ExactLoopAssignmentError::AmbiguousInnerLoop(LoopId(1)))
        );
        assert_eq!(format!("{:?}", fixture.topology), before);
        assert_eq!(fixture.graph, graph_before);
    }
}

#[test]
fn invalid_references_and_options_keep_errors_and_do_not_mutate_inputs() {
    let fixture = Fixture::new(DISJOINT_HOLES, false);
    for invalid in 0..5 {
        let mut candidate = fixture.clone();
        let mut options = IntersectionMaterializeOptions::default();
        match invalid {
            0 => candidate.chain.face.face_id = FaceId(candidate.topology.faces.len()),
            1 => {
                candidate.chain.ordered_edges[0].edge_id =
                    IntersectionEdgeId(candidate.graph.edges.len())
            }
            2 => candidate.start = VertexId(candidate.topology.vertices.len()),
            3 => options.parameter_tolerance = f32::NAN,
            4 => options.max_depth = 0,
            _ => unreachable!(),
        }
        let before = format!("{:?}", candidate.topology);
        let graph_before = candidate.graph.clone();
        assert_eq!(
            candidate.plan(options),
            Err(ExactLoopAssignmentError::InvalidInput),
            "负控编号={invalid}"
        );
        assert_eq!(format!("{:?}", candidate.topology), before);
        assert_eq!(candidate.graph, graph_before);
    }
}
