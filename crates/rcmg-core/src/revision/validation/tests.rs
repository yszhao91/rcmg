//! 人为破坏内部索引验证故障诊断；不通过公开编辑器伪造损坏状态。

// 测试计时依赖宿主std；不进入no_std生产库。
extern crate std;

use super::{RevisionDag, RevisionId, RevisionValidationIssueKind as Kind};
use crate::{RevisionBranchId, RevisionMetadata};
use alloc::{collections::BTreeSet, vec, vec::Vec};

fn history() -> RevisionDag<u32> {
    let main = RevisionBranchId::new(1);
    let mut dag = RevisionDag::new(
        RevisionId::new(0),
        10,
        RevisionMetadata::default(),
        main,
        "main",
    );
    dag.commit(main, RevisionId::new(1), 20, RevisionMetadata::default())
        .unwrap();
    dag.commit(main, RevisionId::new(2), 30, RevisionMetadata::default())
        .unwrap();
    dag
}

fn kinds(dag: &RevisionDag<u32>) -> Vec<Kind> {
    dag.validate()
        .issues
        .into_iter()
        .map(|issue| issue.kind)
        .collect()
}

#[test]
fn missing_parent_is_not_a_cycle() {
    let mut dag = history();
    dag.revisions
        .get_mut(&RevisionId::new(2))
        .unwrap()
        .parents
        .push(RevisionId::new(99));
    assert_eq!(
        kinds(&dag),
        vec![Kind::MissingParent {
            revision_id: RevisionId::new(2),
            parent_id: RevisionId::new(99)
        }]
    );
}

#[test]
fn missing_reverse_index_is_not_a_cycle() {
    let mut dag = history();
    dag.children.get_mut(&RevisionId::new(0)).unwrap().clear();
    assert_eq!(
        kinds(&dag),
        vec![Kind::MissingChildIndex {
            parent_id: RevisionId::new(0),
            child_id: RevisionId::new(1)
        }]
    );
}

#[test]
fn duplicate_parent_is_not_a_cycle() {
    let mut dag = history();
    dag.revisions
        .get_mut(&RevisionId::new(2))
        .unwrap()
        .parents
        .push(RevisionId::new(1));
    assert_eq!(
        kinds(&dag),
        vec![Kind::DuplicateParent {
            revision_id: RevisionId::new(2),
            parent_id: RevisionId::new(1)
        }]
    );
}

#[test]
fn every_three_revision_parent_graph_matches_independent_reachability() {
    for mask in 0..512 {
        let mut dag = history();
        dag.children.clear();
        for node in 0..3 {
            dag.children.insert(RevisionId::new(node), BTreeSet::new());
        }
        for revision in dag.revisions.values_mut() {
            revision.parents.clear();
        }
        let mut reachable = [[false; 3]; 3];
        for (parent, row) in reachable.iter_mut().enumerate() {
            for (child, edge) in row.iter_mut().enumerate() {
                *edge = mask & (1 << (parent * 3 + child)) != 0;
                if *edge {
                    let parent_id = RevisionId::new(parent as u64);
                    let child_id = RevisionId::new(child as u64);
                    dag.revisions
                        .get_mut(&child_id)
                        .unwrap()
                        .parents
                        .push(parent_id);
                    dag.children.get_mut(&parent_id).unwrap().insert(child_id);
                }
            }
        }
        // Floyd可达性oracle不调用生产图/Kahn；自可达当且仅当有环。
        for via in 0..3 {
            for source in 0..3 {
                for target in 0..3 {
                    reachable[source][target] |= reachable[source][via] && reachable[via][target];
                }
            }
        }
        let expected = (0..3).any(|node| reachable[node][node]);
        assert_eq!(
            kinds(&dag).contains(&Kind::Cycle),
            expected,
            "互惠图 mask={mask}"
        );
        // 缺失派生索引必须另外诊断，不能改变作者父关系的循环真值。
        dag.children.clear();
        assert_eq!(
            kinds(&dag).contains(&Kind::Cycle),
            expected,
            "缺索引图 mask={mask}"
        );
    }
}

#[test]
fn validation_keeps_snapshots_and_branch_lifetimes_intact() {
    use alloc::sync::Arc;

    let dag = history();
    let before = dag.revision(RevisionId::new(2)).unwrap().snapshot_arc();
    assert!(dag.validate().is_valid());
    let after = dag.revision(RevisionId::new(2)).unwrap().snapshot_arc();
    assert!(Arc::ptr_eq(&before, &after));
    assert_eq!(*after, 30);
    assert_eq!(
        dag.branch_head(RevisionBranchId::new(1)).unwrap(),
        RevisionId::new(2)
    );
    assert_eq!(
        dag.undo_target(RevisionId::new(2)).unwrap(),
        Some(RevisionId::new(1))
    );
}

#[test]
fn acyclic_parent_graph_does_not_require_monotonic_sequences() {
    let mut dag = history();
    dag.revisions
        .get_mut(&RevisionId::new(1))
        .unwrap()
        .logical_sequence = 2;
    dag.revisions
        .get_mut(&RevisionId::new(2))
        .unwrap()
        .logical_sequence = 1;
    assert!(dag.validate().is_valid());
}

#[test]
fn corrupt_reverse_index_cannot_invent_an_author_cycle() {
    let mut dag = history();
    dag.children
        .get_mut(&RevisionId::new(2))
        .unwrap()
        .insert(RevisionId::new(0));
    assert_eq!(
        kinds(&dag),
        vec![Kind::InvalidChildIndex {
            parent_id: RevisionId::new(2),
            child_id: RevisionId::new(0),
        }]
    );
}

#[test]
#[ignore = "显式运行同配置校验计时，不作为App延迟验收"]
fn profile_valid_history_validation() {
    use self::std::{hint::black_box, println, time::Instant};

    for count in [1024, 4096] {
        let main = RevisionBranchId::new(1);
        let mut dag = RevisionDag::new(
            RevisionId::new(0),
            0_u32,
            RevisionMetadata::default(),
            main,
            "main",
        );
        for id in 1..count {
            dag.commit(
                main,
                RevisionId::new(id),
                id as u32,
                RevisionMetadata::default(),
            )
            .unwrap();
        }
        for monotonic in [true, false] {
            if !monotonic {
                for (id, revision) in &mut dag.revisions {
                    revision.logical_sequence = count - 1 - id.raw();
                }
            }
            for round in 0..7 {
                let begin = Instant::now();
                let report = black_box(&dag).validate();
                let elapsed = begin.elapsed().as_secs_f64() * 1000.0;
                assert!(black_box(report).is_valid());
                println!("nodes={count} monotonic={monotonic} round={round} ms={elapsed:.6}");
            }
        }
    }
}
