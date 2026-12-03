//! 通用排序的独立排列oracle、环/重复边及借用身份合同。

use rcmg_core::DirectedGraph;

#[test]
fn every_three_node_graph_matches_independent_permutation_and_reachability_oracles() {
    let permutations = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for mask in 0..512 {
        let mut graph = DirectedGraph::new();
        let mut reachable = [[false; 3]; 3];
        for node in 0..3 {
            graph.add_node(node);
        }
        for (source, row) in reachable.iter_mut().enumerate() {
            for (target, edge) in row.iter_mut().enumerate() {
                *edge = mask & (1 << (source * 3 + target)) != 0;
                if *edge {
                    graph.add_edge(source, target);
                }
            }
        }
        // 枚举全部排列选出最小合法顺序；不复制生产Kahn入度/就绪集算法。
        let expected = permutations
            .iter()
            .find(|order| {
                (0..3).all(|source| {
                    (0..3).all(|target| {
                        mask & (1 << (source * 3 + target)) == 0
                            || order.iter().position(|node| *node == source)
                                < order.iter().position(|node| *node == target)
                    })
                })
            })
            .map(|order| order.to_vec());
        for middle in 0..3 {
            for source in 0..3 {
                for target in 0..3 {
                    reachable[source][target] |=
                        reachable[source][middle] && reachable[middle][target];
                }
            }
        }
        let cyclic = (0..3).any(|node| reachable[node][node]);
        assert_eq!(expected.is_none(), cyclic, "mask={mask}");
        assert_eq!(graph.try_topological_order(), expected, "mask={mask}");
        let report = graph.analyze();
        assert_eq!(report.cyclic_components.is_empty(), !cyclic, "mask={mask}");
        if let Some(order) = &expected {
            assert_eq!(&report.topological_order, order);
        }
    }
}

#[test]
fn empty_duplicate_and_self_edges_keep_complete_order_contracts() {
    let mut graph = DirectedGraph::<u64>::new();
    assert_eq!(graph.try_topological_order(), Some(vec![]));
    graph.add_node(90);
    graph.add_edge(10, 20);
    graph.add_edge(10, 20);
    assert_eq!(graph.try_topological_order(), Some(vec![10, 20, 90]));
    let snapshot = graph.clone();
    graph.add_edge(90, 90);
    assert_eq!(graph.try_topological_order(), None);
    assert_eq!(graph.analyze().cyclic_components, vec![vec![90]]);
    assert_eq!(snapshot.try_topological_order(), Some(vec![10, 20, 90]));
}

#[test]
fn borrowed_business_identity_is_a_snapshot_of_relations_without_owned_payload_copying() {
    let names = [
        "texture".to_string(),
        "material".to_string(),
        "scene".to_string(),
    ];
    let order = {
        let mut graph = DirectedGraph::new();
        graph.add_edge(names[0].as_str(), names[1].as_str());
        graph.add_edge(names[1].as_str(), names[2].as_str());
        graph.try_topological_order().unwrap()
    };
    assert_eq!(order, ["texture", "material", "scene"]);
    assert_eq!(names[0], "texture");
}
