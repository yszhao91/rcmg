//! 完成序、活动祖先、共享子图及深链栈安全合同。

use rcmg_core::directed_graph::depth_first_finish;

#[test]
fn postorder_preserves_declared_neighbors_and_shared_subgraphs() {
    let edges = [vec![1, 2], vec![2], vec![], vec![1]];
    let result = depth_first_finish([0, 3, 0], |node| edges[*node].iter().copied());
    assert!(!result.cyclic);
    assert_eq!(result.finished, [2, 1, 0, 3]);
    let reversed = [vec![2, 1], vec![2], vec![], vec![1]];
    let result = depth_first_finish([0, 3], |node| reversed[*node].iter().copied());
    assert!(!result.cyclic);
    assert_eq!(result.finished, [2, 1, 0, 3]);
}

#[test]
fn a_back_edge_is_a_cycle_while_finished_cross_edges_are_not() {
    let cyclic = [vec![1], vec![2], vec![0]];
    let result = depth_first_finish([0], |node| cyclic[*node].iter().copied());
    assert!(result.cyclic);
    assert_eq!(result.finished, [2, 1, 0]);
    let self_loop = depth_first_finish([0], |_| [0]);
    assert!(self_loop.cyclic);
    assert_eq!(self_loop.finished, [0]);
}

#[test]
fn reachable_leaves_need_not_be_listed_in_the_roots() {
    let result = depth_first_finish(["root"], |node| (*node == "root").then_some("leaf"));
    assert!(!result.cyclic);
    assert_eq!(result.finished, ["leaf", "root"]);
}

#[test]
fn fifty_thousand_node_chain_does_not_use_the_call_stack() {
    let count = 50_000;
    let result = depth_first_finish([0], |node| (*node + 1 < count).then_some(*node + 1));
    assert!(!result.cyclic);
    assert_eq!(result.finished.len(), count);
    assert_eq!(result.finished.first(), Some(&(count - 1)));
    assert_eq!(result.finished.last(), Some(&0));
}
