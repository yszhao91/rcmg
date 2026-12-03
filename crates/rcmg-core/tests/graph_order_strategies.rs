//! 同一借用内核的队列、节点域和多重边合同。

use rcmg_core::directed_graph::{GraphOrderError, topological_order};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[test]
fn queue_policies_keep_distinct_observable_orders() {
    let nodes = [4, 1, 3, 0, 2];
    let edges = BTreeMap::from([(0, vec![2, 1])]);
    let neighbors = |node: &i32| edges.get(node).into_iter().flatten().copied();
    let sorted = topological_order(nodes.iter().copied(), neighbors, BTreeSet::from([99])).unwrap();
    let fifo = topological_order(nodes.iter().copied(), neighbors, VecDeque::from([99])).unwrap();
    let lifo = topological_order(nodes.iter().copied(), neighbors, vec![99]).unwrap();
    assert!(sorted.complete && fifo.complete && lifo.complete);
    assert_eq!(sorted.order, [0, 1, 2, 3, 4]);
    assert_eq!(fifo.order, [0, 3, 4, 2, 1]);
    assert_eq!(lifo.order, [4, 3, 0, 1, 2]);
}

#[test]
fn prefix_parallel_edges_and_invalid_identities_are_explicit() {
    let graph = [vec![1], vec![0], vec![3, 3], vec![]];
    let result = topological_order(0..4, |n| graph[*n].iter().copied(), BTreeSet::new()).unwrap();
    assert!(!result.complete);
    assert_eq!(result.order, [2, 3]);
    assert_eq!(
        topological_order([0, 0].into_iter(), |_| [1], Vec::new()),
        Err(GraphOrderError::DuplicateNode(0)),
    );
    assert_eq!(
        topological_order([0].into_iter(), |_| [1], Vec::new()),
        Err(GraphOrderError::UnknownTarget(1)),
    );
    let empty = topological_order(std::iter::empty::<u32>(), |_| [], Vec::new()).unwrap();
    assert!(empty.complete && empty.order.is_empty());
}

#[test]
fn borrowed_document_projection_does_not_require_cloneable_payloads() {
    struct Resource {
        prerequisites: Vec<&'static str>,
        data: Box<[u8]>,
    }
    let resources = BTreeMap::from([
        (
            "model",
            Resource {
                prerequisites: vec!["mesh"],
                data: vec![3; 2048].into_boxed_slice(),
            },
        ),
        (
            "mesh",
            Resource {
                prerequisites: vec![],
                data: vec![1; 4096].into_boxed_slice(),
            },
        ),
    ]);
    // 此处用依赖作为出边，得到依赖反向序；领域明确映射方向。
    let result = topological_order(
        resources.keys().copied(),
        |name| resources[name].prerequisites.iter().copied(),
        BTreeSet::new(),
    )
    .unwrap();
    assert!(result.complete);
    assert_eq!(result.order, ["model", "mesh"]);
    assert_eq!(resources["mesh"].data.len(), 4096);
}

#[test]
fn all_three_node_graphs_match_an_independent_reachability_oracle() {
    for mask in 0..512 {
        let mut edges = [Vec::new(), Vec::new(), Vec::new()];
        let mut reachable = [[false; 3]; 3];
        for (source, row) in reachable.iter_mut().enumerate() {
            for (target, edge) in row.iter_mut().enumerate() {
                if mask & (1 << (source * 3 + target)) != 0 {
                    edges[source].push(target);
                    *edge = true;
                }
            }
        }
        for via in 0..3 {
            for source in 0..3 {
                for target in 0..3 {
                    reachable[source][target] |= reachable[source][via] && reachable[via][target];
                }
            }
        }
        let complete = !(0..3).any(|node| reachable[node][node]);
        let neighbors = |node: &usize| edges[*node].iter().copied();
        for result in [
            topological_order(0..3, neighbors, BTreeSet::new()).unwrap(),
            topological_order(0..3, neighbors, VecDeque::new()).unwrap(),
            topological_order(0..3, neighbors, Vec::new()).unwrap(),
        ] {
            assert_eq!(result.complete, complete, "mask={mask}");
            let mut emitted = BTreeSet::new();
            for node in result.order {
                for (source, targets) in edges.iter().enumerate() {
                    if targets.contains(&node) {
                        assert!(emitted.contains(&source), "mask={mask}");
                    }
                }
                assert!(emitted.insert(node));
            }
            let executable: BTreeSet<_> = (0..3)
                .filter(|node| {
                    !(0..3).any(|cycle| {
                        reachable[cycle][cycle] && (cycle == *node || reachable[cycle][*node])
                    })
                })
                .collect();
            assert_eq!(emitted, executable, "最大可执行前缀 mask={mask}");
        }
    }
}
