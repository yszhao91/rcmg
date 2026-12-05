//! 原tests图算法；归集前后保持计算、节点顺序与结果合同。
use super::*;

#[test]
fn spanning_forest_preserves_stable_ties_negative_costs_and_isolated_nodes() {
    let mut graph = Graph::new(5);
    for (from, to, cost) in [
        (0, 1, -2.),
        (1, 2, 3.),
        (2, 3, 2.),
        (0, 3, 8.),
        (1, 3, 5.),
        (0, 2, 3.),
        (2, 3, 2.),
        (4, 4, -100.),
    ] {
        graph.add_edge(NodeId(from), NodeId(to), cost);
    }
    let result = mst::kruskal(&graph);
    assert_eq!(
        result
            .iter()
            .map(|e| (e.from.0, e.to.0, e.cost))
            .collect::<alloc::vec::Vec<_>>(),
        [(0, 1, -2.), (2, 3, 2.), (0, 2, 3.)]
    );
    // 独立枚举三条边并用可达闭包检验连通，不复用被测并查集。
    let edges = [
        (0, 1, -2.),
        (1, 2, 3.),
        (2, 3, 2.),
        (0, 3, 8.),
        (1, 3, 5.),
        (0, 2, 3.),
        (2, 3, 2.),
    ];
    let mut minimum = f32::INFINITY;
    for mask in 0u32..(1 << edges.len()) {
        if mask.count_ones() != 3 {
            continue;
        }
        let mut reached = [true, false, false, false];
        let mut cost = 0.;
        for (i, (_, _, weight)) in edges.iter().enumerate() {
            if mask & (1 << i) != 0 {
                cost += weight;
            }
        }
        for _ in 0..4 {
            for (i, (a, b, _)) in edges.iter().enumerate() {
                if mask & (1 << i) != 0 && (reached[*a] || reached[*b]) {
                    reached[*a] = true;
                    reached[*b] = true;
                }
            }
        }
        if reached.into_iter().all(|x| x) {
            minimum = minimum.min(cost);
        }
    }
    assert_eq!(result.iter().map(|e| e.cost).sum::<f32>(), minimum);
}

#[test]
fn test_graph_creation() {
    let mut graph = Graph::new(5);
    graph.add_edge(NodeId(0), NodeId(1), 1.0);
    assert_eq!(graph.neighbors(NodeId(0)).len(), 1);
}

#[test]
fn test_astar() {
    let mut graph = Graph::new(4);
    graph.nodes[0] = Vec3::new(0.0, 0.0, 0.0);
    graph.nodes[1] = Vec3::new(1.0, 0.0, 0.0);
    graph.nodes[2] = Vec3::new(1.0, 1.0, 0.0);
    graph.nodes[3] = Vec3::new(0.0, 1.0, 0.0);

    graph.add_bidirectional_edge(NodeId(0), NodeId(1), 1.0);
    graph.add_bidirectional_edge(NodeId(1), NodeId(2), 1.0);
    graph.add_bidirectional_edge(NodeId(2), NodeId(3), 1.0);

    let path = astar::find_path(&graph, NodeId(0), NodeId(3), |a, b| {
        astar::euclidean_heuristic(&graph, a, b)
    });

    assert!(path.is_some());
}

#[test]
fn test_dijkstra() {
    let mut graph = Graph::new(3);
    graph.add_bidirectional_edge(NodeId(0), NodeId(1), 1.0);
    graph.add_bidirectional_edge(NodeId(1), NodeId(2), 2.0);

    let (distances, _) = dijkstra::shortest_paths(&graph, NodeId(0));
    assert_eq!(distances[2], 3.0);
}

#[test]
fn test_flow_field() {
    let field = flow_field::FlowField::generate(10, 10, (5, 5), &[]);
    assert!(field.get_direction(0, 0).is_some());
}
