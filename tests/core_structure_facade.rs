//! 库外消费者验证规范基础结构路径；不将导出存在当作性能认证。
#![cfg(feature = "core")]
#[test]
fn root_facade_exposes_original_graph_and_identity_types() {
    let _: Option<rcmg::core::persistent::RevisionDag<i32>> = None;
    let _: Option<rcmg::core::revision_cache::RevisionDerivedCache<u32, u32, i32>> = None;
    let mut graph = rcmg::core::graph::DirectedGraph::new();
    graph.add_edge(0, 1);
    assert_eq!(graph.try_topological_order(), Some(vec![0, 1]));
    let mut set = rcmg::core::graph::DisjointSet::with_len(3);
    set.union(0, 1).unwrap();
    assert_eq!(set.component_count(), 2);
    let mut arena = rcmg::core::identity::GenerationalArena::new();
    let id = arena.insert(3).unwrap();
    assert_eq!(arena.remove(id), Some(3));
    assert!(!arena.contains(id));
    assert_eq!(
        rcmg::core::graph::SegmentTreeSchedule::<usize>::new(4)
            .unwrap()
            .domain_len(),
        4
    );
}

#[test]
fn shared_reduction_facade_exposes_the_owner_state() {
    use rcmg::core::reduction::{CompensatedSum, mean};
    let mut sum = CompensatedSum::<f64>::new();
    for x in [1.0, 2.0, 3.0] {
        sum.add(x);
    }
    assert_eq!(sum.total(), 6.0);
    assert_eq!(mean([f64::MAX; 3].into_iter()), Ok(f64::MAX));
}
