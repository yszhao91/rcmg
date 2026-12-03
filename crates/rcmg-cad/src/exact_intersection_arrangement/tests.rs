use super::*;
use crate::{
    ExactAnalyticSurface, ExactCircle3, ExactIntersectionCurve3, ExactLine,
    IntersectionComponentKind,
    extract_operand_face_chains,
};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::FaceId;

#[test]
fn crossing_edges_keep_explicit_lineage_and_form_two_strands() {
    let (graph, surface) = crossing_graph();
    let mut cuts = alloc::vec![Vec::new(); graph.edges.len()];
    let mut pair_tests = 0;
    collect_face_cuts(
        &graph,
        &[IntersectionEdgeId(0), IntersectionEdgeId(1)],
        surface,
        ExactIntersectionTrimOptions::default(),
        &mut cuts,
        &mut pair_tests,
    )
    .unwrap();
    let arranged = rebuild_graph(&graph, &mut cuts).unwrap();
    assert_eq!(arranged.edges.len(), 4);
    assert_eq!(arranged.nodes.len(), 5);
    assert_eq!(arranged.edges[0].strand_id, arranged.edges[1].strand_id);
    assert_eq!(arranged.edges[0].parent_edge, arranged.edges[1].parent_edge);
    assert_ne!(arranged.edges[0].strand_id, arranged.edges[2].strand_id);
    let chains = extract_operand_face_chains(&arranged, IntersectionOperand::Target).unwrap();
    assert_eq!(chains.len(), 2);
    assert!(chains.iter().all(|chain| {
        chain.kind == IntersectionComponentKind::OpenChain && chain.edges.len() == 2
    }));
}

#[test]
fn closed_loop_survives_two_high_order_nodes_without_guessing() {
    let target = target_face();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    let square = [
        (XYZ::new(-1.0, -1.0, 0.0), XYZ::new(0.0, 1.0, 0.0)),
        (XYZ::new(-1.0, 1.0, 0.0), XYZ::new(1.0, 0.0, 0.0)),
        (XYZ::new(1.0, 1.0, 0.0), XYZ::new(0.0, -1.0, 0.0)),
        (XYZ::new(1.0, -1.0, 0.0), XYZ::new(-1.0, 0.0, 0.0)),
    ];
    for (index, (origin, direction)) in square.into_iter().enumerate() {
        add_line(&mut graph, origin, direction, (0.0, 2.0), target, index);
    }
    add_line(
        &mut graph,
        XYZ::new(-2.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        (0.0, 4.0),
        target,
        4,
    );
    let surface = plane();
    let edges = (0..graph.edges.len())
        .map(IntersectionEdgeId)
        .collect::<Vec<_>>();
    let mut cuts = alloc::vec![Vec::new(); graph.edges.len()];
    let mut pair_tests = 0;
    collect_face_cuts(
        &graph,
        &edges,
        surface,
        ExactIntersectionTrimOptions::default(),
        &mut cuts,
        &mut pair_tests,
    )
    .unwrap();
    let arranged = rebuild_graph(&graph, &mut cuts).unwrap();
    let chains = extract_operand_face_chains(&arranged, IntersectionOperand::Target).unwrap();
    assert_eq!(chains.len(), 2);
    assert!(chains
        .iter()
        .any(|chain| chain.kind == IntersectionComponentKind::ClosedLoop));
    assert!(chains
        .iter()
        .any(|chain| chain.kind == IntersectionComponentKind::OpenChain));
}

#[test]
fn rebuild_discards_segment_absorbed_by_an_existing_node_cluster() {
    let target = target_face();
    let tolerance = 1.0e-3;
    let mut graph = ExactIntersectionGraph::new(tolerance).unwrap();
    add_line(
        &mut graph,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        (-2.0, 2.0),
        target,
        0,
    );
    add_line(
        &mut graph,
        XYZ::new(-0.75 * tolerance, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        (0.0, 1.5 * tolerance),
        target,
        1,
    );
    let mut cuts = alloc::vec![alloc::vec![0.0], Vec::new()];

    let rebuilt = rebuild_graph(&graph, &mut cuts).unwrap();

    assert_eq!(rebuilt.edges.len(), 2);
    assert_eq!(rebuilt.nodes.len(), 3);
}

#[test]
fn rebuild_preserves_a_complete_periodic_circle_as_one_closed_edge() {
    let target = target_face();
    let mut graph = ExactIntersectionGraph::new(1.0e-5).unwrap();
    graph
        .add_segment(
            ExactIntersectionCurve3::Circle(ExactCircle3 {
                center: XYZ::new(0.0, 0.0, 0.0),
                normal: XYZ::new(0.0, 0.0, 1.0),
                radius: 7.0,
            }),
            (0.0, core::f32::consts::TAU),
            target,
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: FaceId(0),
            },
            "complete-circle".into(),
        )
        .unwrap();
    let mut cuts = alloc::vec![Vec::new()];

    let rebuilt = rebuild_graph(&graph, &mut cuts).unwrap();

    assert_eq!(rebuilt.edges.len(), 1);
    assert_eq!(rebuilt.nodes.len(), 1);
    let chains = extract_operand_face_chains(&rebuilt, IntersectionOperand::Target).unwrap();
    assert_eq!(chains.len(), 1);
    assert_eq!(chains[0].kind, IntersectionComponentKind::ClosedLoop);
}

#[test]
fn collinear_overlap_is_split_only_at_curve_level_endpoints() {
    let target = target_face();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    add_line(
        &mut graph,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        (0.0, 10.0),
        target,
        0,
    );
    add_line(
        &mut graph,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        (2.0, 8.0),
        target,
        1,
    );

    let mut cuts = alloc::vec![Vec::new(); graph.edges.len()];
    spatial_endpoint::collect_global_endpoint_cuts(&graph, &mut cuts);
    let mut pair_tests = 0;
    collect_face_cuts(
        &graph,
        &[IntersectionEdgeId(0), IntersectionEdgeId(1)],
        plane(),
        ExactIntersectionTrimOptions::default(),
        &mut cuts,
        &mut pair_tests,
    )
    .unwrap();
    let arranged = rebuild_graph(&graph, &mut cuts).unwrap();

    assert_eq!(arranged.edges.len(), 4);
}

#[test]
fn circular_overlap_is_split_only_at_curve_level_endpoints() {
    let target = target_face();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    for (index, range) in [
        (0.0, core::f32::consts::PI),
        (
            core::f32::consts::FRAC_PI_2,
            core::f32::consts::PI * 1.5,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        graph
            .add_segment(
                ExactIntersectionCurve3::Circle(ExactCircle3 {
                    center: XYZ::ZERO,
                    normal: XYZ::new(0.0, 0.0, 1.0),
                    radius: 4.0,
                }),
                range,
                target,
                IntersectionFaceRef {
                    operand: IntersectionOperand::Tool(0),
                    face_id: FaceId(index),
                },
                alloc::format!("circle-{index}"),
            )
            .unwrap();
    }

    let mut cuts = alloc::vec![Vec::new(); graph.edges.len()];
    spatial_endpoint::collect_global_endpoint_cuts(&graph, &mut cuts);
    let mut pair_tests = 0;
    collect_face_cuts(
        &graph,
        &[IntersectionEdgeId(0), IntersectionEdgeId(1)],
        plane(),
        ExactIntersectionTrimOptions::default(),
        &mut cuts,
        &mut pair_tests,
    )
    .unwrap();
    let arranged = rebuild_graph(&graph, &mut cuts).unwrap();

    assert_eq!(arranged.edges.len(), 4);
    assert_eq!(pair_tests, 0, "同圆支撑不得进入离散弦两两比较");
}

#[test]
fn spatial_pair_filter_keeps_crossings_and_rejects_remote_curves() {
    let target = target_face();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    add_line(
        &mut graph,
        XYZ::new(-1.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        (0.0, 2.0),
        target,
        0,
    );
    add_line(
        &mut graph,
        XYZ::new(0.0, -1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        (0.0, 2.0),
        target,
        1,
    );
    add_line(
        &mut graph,
        XYZ::new(100.0, -1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        (0.0, 2.0),
        target,
        2,
    );
    let edges = [
        IntersectionEdgeId(0),
        IntersectionEdgeId(1),
        IntersectionEdgeId(2),
    ];

    let pairs = spatial_endpoint::candidate_edge_pairs(&graph, &edges, graph.tolerance);

    assert_eq!(pairs, alloc::vec![(0, 1)]);
}

fn crossing_graph() -> (ExactIntersectionGraph, FaceParameterization<'static>) {
    let target = target_face();
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    add_line(
        &mut graph,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        (-1.0, 1.0),
        target,
        0,
    );
    add_line(
        &mut graph,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        (-1.0, 1.0),
        target,
        1,
    );
    (graph, plane())
}

fn add_line(
    graph: &mut ExactIntersectionGraph,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    range: (f32, f32),
    target: IntersectionFaceRef,
    tool_index: usize,
) {
    graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine { origin, direction }),
            range,
            target,
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: FaceId(tool_index),
            },
            alloc::format!("diagnostic-{tool_index}"),
        )
        .unwrap();
}

fn target_face() -> IntersectionFaceRef {
    IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    }
}

fn plane() -> FaceParameterization<'static> {
    FaceParameterization::analytic(ExactAnalyticSurface::Plane(PlaneSurface::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )))
}
