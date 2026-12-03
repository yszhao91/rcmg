use super::*;

fn metadata(label: &str) -> RevisionMetadata {
    RevisionMetadata {
        label: label.into(),
        command_digest: None,
    }
}

#[test]
fn branch_commit_and_snapshot_access_are_stable() {
    let main = RevisionBranchId::new(1);
    let root = RevisionId::new(10);
    let mut dag = RevisionDag::new(root, 4_u32, metadata("root"), main, "main");
    dag.commit(main, RevisionId::new(11), 8, metadata("double"))
        .unwrap();

    assert_eq!(*dag.snapshot(root).unwrap(), 4);
    assert_eq!(*dag.snapshot(RevisionId::new(11)).unwrap(), 8);
    assert_eq!(dag.undo_target(RevisionId::new(11)).unwrap(), Some(root));
    assert!(dag.validate().is_valid());
}

#[test]
fn merge_tracks_primary_and_secondary_parents() {
    let main = RevisionBranchId::new(1);
    let feature = RevisionBranchId::new(2);
    let root = RevisionId::new(1);
    let mut dag = RevisionDag::new(root, 0_i32, metadata("root"), main, "main");
    dag.create_branch(feature, "feature", root).unwrap();
    dag.commit(feature, RevisionId::new(2), 20, metadata("feature"))
        .unwrap();
    dag.commit(main, RevisionId::new(3), 30, metadata("main"))
        .unwrap();
    dag.commit_merge(
        main,
        RevisionId::new(4),
        40,
        metadata("merge"),
        alloc::vec![RevisionId::new(2)],
    )
    .unwrap();

    let merge = dag.revision(RevisionId::new(4)).unwrap();
    assert_eq!(
        merge.parents,
        alloc::vec![RevisionId::new(3), RevisionId::new(2)]
    );
    assert!(
        dag.is_ancestor(RevisionId::new(2), RevisionId::new(4))
            .unwrap()
    );
    assert_eq!(dag.statistics().merge_revision_count, 1);
}

#[test]
fn isolated_edit_rejects_moved_branch_head() {
    let main = RevisionBranchId::new(1);
    let root = RevisionId::new(1);
    let mut dag = RevisionDag::new(root, 1_u32, metadata("root"), main, "main");
    let mut edit = dag.begin_edit(main).unwrap();
    *edit.value_mut() = 2;
    dag.commit(main, RevisionId::new(2), 3, metadata("concurrent"))
        .unwrap();

    let error = edit
        .commit(&mut dag, RevisionId::new(3), metadata("stale"))
        .unwrap_err();
    assert_eq!(
        error,
        RevisionError::BranchHeadMoved {
            branch_id: main,
            expected: root,
            actual: RevisionId::new(2),
        }
    );
}

#[test]
fn redo_reports_all_fork_candidates() {
    let main = RevisionBranchId::new(1);
    let root = RevisionId::new(1);
    let mut dag = RevisionDag::new(root, 0_u8, metadata("root"), main, "main");
    dag.commit(main, RevisionId::new(2), 1, metadata("first"))
        .unwrap();
    dag.move_branch_head(main, root).unwrap();
    dag.commit(main, RevisionId::new(3), 2, metadata("second"))
        .unwrap();

    assert_eq!(
        dag.redo_candidates(root).unwrap(),
        alloc::vec![RevisionId::new(2), RevisionId::new(3),]
    );
}
