//! 手工两矩形有向边表作独立组合oracle；坐标与几何认证不属于本函数。
use super::*;
use crate::{CurveGeometry, EdgeOrientation, SurfaceGeometry, VertexId};
use rcmg_core::XYZ;
fn fixture() -> BRepTopology {
    let mut topology = BRepTopology::new();
    for p in [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [2., 0., 0.],
        [2., 1., 0.],
    ] {
        topology.add_vertex(XYZ::new(p[0], p[1], p[2]));
    }
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (1, 4), (4, 5), (5, 2)] {
        topology.add_edge(
            VertexId(a),
            VertexId(b),
            CurveGeometry::Line {
                start: topology.vertices[a].point,
                end: topology.vertices[b].point,
            },
            (0., 1.),
        );
    }
    let a = topology.add_loop(true);
    topology.loops[a.0].edges = [0, 1, 2, 3]
        .map(|i| OrientedEdge::forward(EdgeId(i)))
        .to_vec();
    let b = topology.add_loop(true);
    topology.loops[b.0].edges = alloc::vec![
        OrientedEdge::forward(EdgeId(4)),
        OrientedEdge::forward(EdgeId(5)),
        OrientedEdge::forward(EdgeId(6)),
        OrientedEdge::reversed(EdgeId(1))
    ];
    topology.add_face(SurfaceGeometry::Plane(rcmg_surface::PlaneSurface::xy()), a);
    topology.add_face(SurfaceGeometry::Plane(rcmg_surface::PlaneSurface::xy()), b);
    topology
}

#[test]
fn join_outer_keeps_exact_cyclic_order_and_all_unselected_edges() {
    let t = fixture();
    let result = join_brep_face_outer_boundaries(&t, FaceId(0), FaceId(1), EdgeId(1), 8).unwrap();
    assert_eq!(
        result.iter().map(|e| e.edge_id.0).collect::<Vec<_>>(),
        alloc::vec![2, 3, 0, 4, 5, 6]
    );
    assert!(
        result
            .iter()
            .all(|e| e.orientation == EdgeOrientation::Forward)
    );
    assert_eq!(t.edges.len(), 7);
    assert_eq!(t.faces.len(), 2);
}

#[test]
fn join_outer_refuses_wrong_direction_multiple_shared_edges_and_budget_before_partial_output() {
    let t = fixture();
    assert_eq!(
        join_brep_face_outer_boundaries(&t, FaceId(0), FaceId(1), EdgeId(1), 7),
        Err(OuterBoundaryJoinError::Budget)
    );
    let mut wrong = t.clone();
    wrong.loops[1].edges[3] = OrientedEdge::forward(EdgeId(1));
    assert_eq!(
        join_brep_face_outer_boundaries(&wrong, FaceId(0), FaceId(1), EdgeId(1), 8),
        Err(OuterBoundaryJoinError::UnsupportedSeparator)
    );
    let mut common = t.clone();
    common.loops[1].edges[0] = OrientedEdge::forward(EdgeId(0));
    assert_eq!(
        join_brep_face_outer_boundaries(&common, FaceId(0), FaceId(1), EdgeId(1), 8),
        Err(OuterBoundaryJoinError::UnsupportedSeparator)
    );
    let mut open = t;
    open.edges[6].end_vertex = VertexId(3);
    assert_eq!(
        join_brep_face_outer_boundaries(&open, FaceId(0), FaceId(1), EdgeId(1), 8),
        Err(OuterBoundaryJoinError::NonSimpleBoundary)
    );
}

#[test]
fn join_outer_checks_original_separator_even_when_remaining_edges_form_a_closed_ring() {
    let mut t = fixture();
    t.edges[1].start_vertex = VertexId(usize::MAX);
    assert_eq!(
        join_brep_face_outer_boundaries(&t, FaceId(0), FaceId(1), EdgeId(1), 8),
        Err(OuterBoundaryJoinError::InvalidTopology)
    );
    t.edges[1].start_vertex = VertexId(0);
    assert_eq!(
        join_brep_face_outer_boundaries(&t, FaceId(0), FaceId(1), EdgeId(1), 8),
        Err(OuterBoundaryJoinError::NonSimpleBoundary)
    );
}

#[test]
fn edge_use_and_face_entry_share_the_same_unique_sequence_body() {
    let t = fixture();
    let a = &t.loops[t.faces[0].outer_loop.0].edges;
    let b = &t.loops[t.faces[1].outer_loop.0].edges;
    assert_eq!(
        join_brep_outer_edge_uses(&t, a, b, EdgeId(1), 8).unwrap(),
        join_brep_face_outer_boundaries(&t, FaceId(0), FaceId(1), EdgeId(1), 8).unwrap()
    );
    assert!(matches!(
        join_brep_outer_edge_uses(&t, a, b, EdgeId(1), 7),
        Err(OuterBoundaryJoinError::Budget)
    ));
    assert!(matches!(
        join_brep_outer_edge_uses(&t, &[], b, EdgeId(1), 8),
        Err(OuterBoundaryJoinError::UnsupportedSeparator)
    ));
}
