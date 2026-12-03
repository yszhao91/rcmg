//! 在std和核心no_std+libm两种配置下运行相同的公开所有权/回滚合同。

use rcmg_core::{
    DisjointSet, DisjointSetError, DynamicConnectivityOperation as Op, GenerationalArena,
    RollbackDisjointSet, ScopedGenerationalArena, SegmentTreeSchedule, SegmentTreeScheduleVisitor,
    solve_offline_dynamic_connectivity,
};

#[test]
fn connectivity_backends_keep_their_distinct_update_and_rollback_contracts() {
    let mut growing = DisjointSet::with_len(4);
    let mut reversible = RollbackDisjointSet::with_len(4);
    for (left, right) in [(0, 1), (1, 2), (0, 2)] {
        assert_eq!(growing.union(left, right), reversible.union(left, right));
    }
    assert_eq!(growing.component_count(), 2);
    assert!(!growing.connected(0, 3).unwrap());
    let snapshot = reversible.snapshot();
    reversible.union(2, 3).unwrap();
    assert!(reversible.connected(0, 3).unwrap());
    reversible.rollback(snapshot).unwrap();
    assert!(!reversible.connected(0, 3).unwrap());
    assert_eq!(reversible.component_count(), 2);
    assert!(matches!(
        reversible.find(4),
        Err(DisjointSetError::IndexOutOfBounds { .. })
    ));
}

#[test]
fn offline_connectivity_preserves_parallel_edges_and_removal_lifetimes() {
    let operations = [
        Op::AddEdge { left: 0, right: 1 },
        Op::AddEdge { left: 1, right: 0 },
        Op::AddEdge { left: 1, right: 2 },
        Op::QueryConnected { left: 0, right: 2 },
        Op::RemoveEdge { left: 0, right: 1 },
        Op::QueryConnected { left: 0, right: 2 },
        Op::RemoveEdge { left: 1, right: 0 },
        Op::QueryConnected { left: 0, right: 2 },
        Op::QueryConnected { left: 3, right: 3 },
        Op::QueryConnected { left: 3, right: 0 },
    ];
    let actual: Vec<_> = solve_offline_dynamic_connectivity(4, &operations)
        .unwrap()
        .into_iter()
        .map(|answer| (answer.operation_index, answer.connected))
        .collect();
    // 手算图：去掉一份0—1仍连通，去掉第二份才断开；孤立点自连通。
    assert_eq!(
        actual,
        [(3, true), (5, true), (7, false), (8, true), (9, false)]
    );
}

#[test]
fn arena_slot_reuse_and_cross_document_handles_remain_distinct() {
    let mut arena = GenerationalArena::new();
    let old = arena.insert("旧对象").unwrap();
    assert_eq!(arena.remove(old), Some("旧对象"));
    let new = arena.insert("新对象").unwrap();
    assert_eq!(old.index(), new.index());
    assert_ne!(old.generation(), new.generation());
    assert_eq!(arena.get(old), None);
    assert_eq!(arena.get(new), Some(&"新对象"));
    let mut document_a = ScopedGenerationalArena::new("A");
    let mut document_b = ScopedGenerationalArena::new("B");
    let handle_a = document_a.insert(10).unwrap();
    let handle_b = document_b.insert(20).unwrap();
    assert_eq!(document_b.get(&handle_a), None);
    assert_eq!(document_a.get(&handle_b), None);
    assert_eq!(document_a.get(&handle_a), Some(&10));
}

#[derive(Default)]
struct IntervalVisitor {
    active: i32,
    leaves: Vec<i32>,
    fail_at: Option<usize>,
}

impl SegmentTreeScheduleVisitor<i32> for IntervalVisitor {
    type Checkpoint = i32;
    type Error = &'static str;

    fn checkpoint(&mut self) -> i32 {
        self.active
    }
    fn apply(&mut self, value: &i32) -> Result<(), Self::Error> {
        self.active += value;
        Ok(())
    }
    fn visit_leaf(&mut self, index: usize) -> Result<(), Self::Error> {
        if self.fail_at == Some(index) {
            return Err("领域主动终止");
        }
        self.leaves.push(self.active);
        Ok(())
    }
    fn rollback(&mut self, checkpoint: i32) -> Result<(), Self::Error> {
        self.active = checkpoint;
        Ok(())
    }
}

#[test]
fn schedule_adapter_restores_state_after_success_and_domain_failure() {
    let mut schedule = SegmentTreeSchedule::new(4).unwrap();
    schedule.insert(0..4, 2).unwrap();
    schedule.insert(1..3, 3).unwrap();
    let mut normal = IntervalVisitor::default();
    schedule.traverse(&mut normal).unwrap();
    assert_eq!(normal.leaves, [2, 5, 5, 2]);
    assert_eq!(normal.active, 0);
    let mut failing = IntervalVisitor {
        fail_at: Some(2),
        ..IntervalVisitor::default()
    };
    assert_eq!(schedule.traverse(&mut failing), Err("领域主动终止"));
    assert_eq!(failing.leaves, [2, 5]);
    assert_eq!(failing.active, 0);
}
