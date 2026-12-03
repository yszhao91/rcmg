//! 独立手工有向cell关系，只测Owner消费合同，不造DSU/几何分类或替代真实17V门。
use crate::planar_arrangement::*;
use alloc::{collections::BTreeSet, vec, vec::Vec};

fn graph() -> (PlanarArrangement<usize>, BTreeSet<usize>) {
    let mut graph = PlanarArrangement::default();
    for (i, p) in [[0., 0.], [1., 0.]].into_iter().enumerate() {
        graph.nodes.push(PlanarNode {
            id: format!("node{i}"),
            point: p,
            outgoing: Vec::new(),
        });
    }
    for i in 0..3 {
        graph.faces.push(PlanarFace {
            id: format!("face{i}"),
            outer_cycle: 0,
            inner_cycles: Vec::new(),
            source_ids: Vec::new(),
            signed_area: 1.,
            bounds: Default::default(),
            nesting_depth: 0,
        });
    }
    // wall10/11是外边，wall12隔离face2；非wall18联通0/1；非wall19桥两侧同face1。
    for (source, left, right) in [
        (10, Some(0), None),
        (11, Some(2), None),
        (18, Some(0), Some(1)),
        (12, Some(1), Some(2)),
        (19, Some(1), Some(1)),
    ] {
        let at = graph.half_edges.len();
        for (index, origin, target, twin, face, a, b) in [
            (at, 0, 1, at + 1, left, 0., 1.),
            (at + 1, 1, 0, at, right, 1., 0.),
        ] {
            graph.half_edges.push(PlanarHalfEdge {
                id: format!("half{index}"),
                origin,
                target,
                twin,
                next: None,
                previous: None,
                cycle: None,
                face,
                source_id: source,
                parameter_start: a,
                parameter_end: b,
                tangent: [b - a, 0.],
            });
        }
    }
    (graph, [10, 11, 12].into_iter().collect())
}

#[test]
fn walls_nonwalls_same_face_bridges_and_unseeded_void_follow_hand_graph() {
    let (graph, walls) = graph();
    let owners = label_planar_face_owners(&graph, &walls, &[(0, 7), (2, 9)], 100).unwrap();
    assert_eq!(owners, vec![Some(7), Some(7), Some(9)]);
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &[(0, 7)], 100).unwrap(),
        vec![Some(7), Some(7), None]
    );
    assert_eq!(
        label_planar_face_owners::<_, usize>(&graph, &walls, &[], 100).unwrap(),
        vec![None, None, None]
    );
    // 消费级kernel不要求seed所在半边是wall；它只须是有界材料侧。
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &[(8, 7)], 100).unwrap(),
        vec![Some(7), Some(7), None]
    );
    let mut closed = graph.clone();
    for at in [8, 9] {
        closed.half_edges[at].origin = 0;
        closed.half_edges[at].target = 0;
    }
    assert_eq!(
        label_planar_face_owners(&closed, &walls, &[(8, 7)], 100).unwrap(),
        vec![Some(7), Some(7), None]
    );
    for at in [8, 9] {
        closed.half_edges[at].face = None;
    }
    assert_eq!(
        label_planar_face_owners(&closed, &walls, &[(0, 7)], 100).unwrap(),
        vec![Some(7), Some(7), None]
    );
}

#[test]
fn conflicting_and_unbounded_seeds_and_unbounded_leak_reject() {
    let (graph, mut walls) = graph();
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &[(0, 7), (6, 9)], 100),
        Err(PlanarFaceOwnerError::ConflictingOwners)
    );
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &[(1, 7)], 100),
        Err(PlanarFaceOwnerError::InvalidSeed)
    );
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &[(graph.half_edges.len(), 7)], 100),
        Err(PlanarFaceOwnerError::InvalidSeed)
    );
    walls.remove(&10);
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &[(0, 7)], 100),
        Err(PlanarFaceOwnerError::UnboundedOwner)
    );
}

#[test]
fn invalid_twin_source_endpoint_face_and_unknown_wall_reject() {
    let (original, walls) = graph();
    for mode in 0..5 {
        let mut graph = original.clone();
        match mode {
            0 => graph.half_edges[0].twin = usize::MAX,
            1 => graph.half_edges[1].twin = 1,
            2 => graph.half_edges[1].source_id = 999,
            3 => graph.half_edges[0].origin = graph.nodes.len(),
            _ => graph.half_edges[0].face = Some(graph.faces.len()),
        }
        assert_eq!(
            label_planar_face_owners(&graph, &walls, &[(0, 7)], 100),
            Err(PlanarFaceOwnerError::InvalidTopology)
        );
    }
    let mut unknown = walls;
    unknown.insert(999);
    assert_eq!(
        label_planar_face_owners(&original, &unknown, &[(0, 7)], 100),
        Err(PlanarFaceOwnerError::InvalidTopology)
    );
}

#[test]
fn exact_structural_budget_is_checked_before_work_without_mutating_input() {
    let (graph, walls) = graph();
    let before = graph.clone();
    let seeds = [(0, 7), (2, 9)];
    let entries = graph.faces.len() + 1 + graph.half_edges.len() + walls.len() + seeds.len();
    assert_eq!(entries, 19);
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &seeds, entries).unwrap(),
        vec![Some(7), Some(7), Some(9)]
    );
    assert_eq!(
        label_planar_face_owners(&graph, &walls, &seeds, entries - 1),
        Err(PlanarFaceOwnerError::Budget)
    );
    assert_eq!(graph, before);
}
