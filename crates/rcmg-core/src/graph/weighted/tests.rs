use super::*;
use crate::graph::{Edge, NodeId};
use alloc::{vec, vec::Vec};

fn edge(from: usize, to: usize, cost: f32) -> Edge {
    Edge {
        from: NodeId(from),
        to: NodeId(to),
        cost,
    }
}

#[test]
fn directed_logistics_network_preserves_unreachable_and_zero_cost() {
    let graph = WeightedGraph::new(
        5,
        &[
            edge(0, 1, 8.0),
            edge(0, 2, 1.0),
            edge(2, 1, 0.0),
            edge(1, 3, 2.0),
        ],
        GraphLimits::default(),
    )
    .unwrap();
    for algorithm in [GraphSearch::Dijkstra, GraphSearch::AStar] {
        assert_eq!(
            shortest_path(&graph, NodeId(0), NodeId(3), algorithm).unwrap(),
            Some(ShortestPath {
                nodes: vec![NodeId(0), NodeId(2), NodeId(1), NodeId(3)],
                cost: 3.0
            })
        );
        assert_eq!(
            shortest_path(&graph, NodeId(3), NodeId(0), algorithm).unwrap(),
            None
        );
        assert_eq!(
            shortest_path(&graph, NodeId(2), NodeId(2), algorithm)
                .unwrap()
                .unwrap()
                .cost,
            0.0
        );
    }
    assert_eq!(
        distances(&graph, NodeId(0)).unwrap(),
        vec![Some(0.0), Some(1.0), Some(1.0), Some(3.0), None]
    );
}

#[test]
fn arbitrary_weight_graphs_match_independent_bellman_ford_oracle() {
    // 不复用搜索堆/父节点算法；固定多个带环、重复边和零代价图逐源验证。
    for seed in 0..12 {
        let edges = (0..7)
            .flat_map(|from| {
                (0..7)
                    .filter(move |to| (from * 13 + to * 7 + seed) % 4 == 0)
                    .map(move |to| edge(from, to, ((from + 3 * to + seed) % 9) as f32))
            })
            .collect::<Vec<_>>();
        let graph = WeightedGraph::new(7, &edges, GraphLimits::default()).unwrap();
        for start in 0..7 {
            let mut oracle = [f32::INFINITY; 7];
            oracle[start] = 0.0;
            for _ in 0..6 {
                for edge in &edges {
                    oracle[edge.to.0] = oracle[edge.to.0].min(oracle[edge.from.0] + edge.cost);
                }
            }
            for (goal, cost) in oracle.iter().copied().enumerate() {
                for strategy in [GraphSearch::Dijkstra, GraphSearch::AStar] {
                    assert_eq!(
                        shortest_path(&graph, NodeId(start), NodeId(goal), strategy)
                            .unwrap()
                            .map(|p| p.cost),
                        cost.is_finite().then_some(cost)
                    );
                }
            }
        }
    }
}

#[test]
fn malformed_graphs_fail_before_backend_indexing() {
    for cost in [-1.0, f32::NAN, f32::INFINITY, f32::MAX] {
        assert!(matches!(
            WeightedGraph::new(2, &[edge(0, 1, cost)], GraphLimits::default()),
            Err(GraphError::InvalidWeight(0))
        ));
    }
    assert!(matches!(
        WeightedGraph::new(2, &[edge(2, 0, 1.0)], GraphLimits::default()),
        Err(GraphError::InvalidNode(2))
    ));
    assert!(matches!(
        WeightedGraph::new(3, &[], GraphLimits { nodes: 2, edges: 0 }),
        Err(GraphError::Budget)
    ));
    let graph = WeightedGraph::new(2, &[], GraphLimits::default()).unwrap();
    assert_eq!(
        shortest_path(&graph, NodeId(0), NodeId(3), GraphSearch::Dijkstra),
        Err(GraphError::InvalidNode(3))
    );
}
