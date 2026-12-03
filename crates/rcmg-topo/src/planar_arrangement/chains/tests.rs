//! 手工节点/边关联oracle；不调用Arrangement构图来制造预期顺序。
use super::super::{PlanarHalfEdge, PlanarNode};
use super::*;
use alloc::{format, vec};

fn graph(edges: &[(usize, usize)], nodes: usize) -> PlanarArrangement<usize> {
    let mut graph = PlanarArrangement {
        nodes: (0..nodes)
            .map(|at| PlanarNode {
                id: format!("node-{at}"),
                point: [at as f32, 0.],
                outgoing: Vec::new(),
            })
            .collect(),
        ..Default::default()
    };
    for (source_id, &(a, b)) in edges.iter().enumerate() {
        let base = graph.half_edges.len();
        for (origin, target, parameter_start, parameter_end, twin) in
            [(a, b, 0., 1., base + 1), (b, a, 1., 0., base)]
        {
            let at = graph.half_edges.len();
            graph.nodes[origin].outgoing.push(at);
            graph.half_edges.push(PlanarHalfEdge {
                id: format!("half-{at}"),
                origin,
                target,
                twin,
                next: None,
                previous: None,
                cycle: None,
                face: None,
                source_id,
                parameter_start,
                parameter_end,
                tangent: [1., 0.],
            });
        }
    }
    graph
}

#[test]
fn shuffled_half_edges_keep_original_ids_and_order_each_disconnected_chain() {
    let g = graph(&[(2, 1), (0, 1), (4, 3)], 5);
    let ordered = order_planar_open_chains(&g, &[5, 0, 3], 9).unwrap();
    assert_eq!(ordered, vec![vec![2, 1], vec![5]]);
    let vertices = ordered
        .iter()
        .map(|chain| {
            let mut nodes = vec![g.half_edges[chain[0]].origin];
            nodes.extend(chain.iter().map(|&at| g.half_edges[at].target));
            nodes
        })
        .collect::<Vec<_>>();
    assert_eq!(vertices, vec![vec![0, 1, 2], vec![3, 4]]);
}

#[test]
fn cycles_branches_duplicates_invalid_twins_and_budget_are_rejected() {
    let cycle = graph(&[(0, 1), (1, 2), (2, 0)], 3);
    assert_eq!(
        order_planar_open_chains(&cycle, &[0, 2, 4], 9),
        Err(PlanarOpenChainError::ClosedCycle)
    );
    let branch = graph(&[(0, 1), (1, 2), (1, 3)], 4);
    assert_eq!(
        order_planar_open_chains(&branch, &[0, 2, 4], 9),
        Err(PlanarOpenChainError::Branch)
    );
    assert_eq!(
        order_planar_open_chains(&branch, &[0, 1], 6),
        Err(PlanarOpenChainError::InvalidHalfEdge)
    );
    assert_eq!(
        order_planar_open_chains(&branch, &[99], 3),
        Err(PlanarOpenChainError::InvalidHalfEdge)
    );
    assert_eq!(
        order_planar_open_chains(&branch, &[0], 2),
        Err(PlanarOpenChainError::Budget)
    );
    let mut bad = graph(&[(0, 1)], 2);
    bad.half_edges[1].twin = 1;
    assert_eq!(
        order_planar_open_chains(&bad, &[0], 3),
        Err(PlanarOpenChainError::InvalidHalfEdge)
    );
    assert!(order_planar_open_chains(&bad, &[], 0).unwrap().is_empty());
}

#[test]
fn shared_face_chains_include_old_edges_ignore_dangling_bridges_and_keep_region_keys() {
    let mut g = graph(&[(2, 1), (0, 1), (1, 3), (4, 5)], 6);
    for at in [0, 2, 6] {
        g.half_edges[at].face = Some(0);
        g.half_edges[at + 1].face = Some(1);
    }
    g.half_edges[4].face = Some(0);
    g.half_edges[5].face = Some(0);
    let candidates = [(8, 0), (8, 2), (8, 4), (9, 6)];
    assert_eq!(
        planar_region_separator_chains(&g, &candidates, 16).unwrap(),
        vec![(8, vec![2, 1]), (9, vec![6])]
    );
    assert_eq!(
        planar_region_separator_chains(&g, &candidates, 15),
        Err(PlanarOpenChainError::Budget)
    );
    g.half_edges[7].face = None;
    assert_eq!(
        planar_region_separator_chains(&g, &candidates, 16),
        Err(PlanarOpenChainError::UnboundedSide)
    );
}
