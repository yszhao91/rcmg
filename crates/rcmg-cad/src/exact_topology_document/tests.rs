use rcmg_core::{RevisionBranchId, RevisionId, RevisionMetadata};
use rcmg_topo::{BRepTopology, ExactBRepValidationOptions};

use super::*;
use crate::{ExactTopologyMigration, ExactTopologyNameTable};

#[test]
fn empty_exact_topology_can_commit_with_complete_empty_migration() {
    let root = RevisionId::new(1);
    let child = RevisionId::new(2);
    let branch = RevisionBranchId::new(1);
    let mut document = ExactTopologyDocument::new(
        root,
        BRepTopology::new(),
        ExactTopologyNameTable::new(root),
        RevisionMetadata::default(),
        branch,
        "main",
        ExactBRepValidationOptions::default(),
    )
    .unwrap();
    let edit = document.begin_edit(branch).unwrap();
    let report = edit
        .commit(
            &mut document,
            child,
            ExactTopologyNameTable::new(child),
            ExactTopologyMigration::new(root, child),
            RevisionMetadata::default(),
        )
        .unwrap();
    assert_eq!(report.revision_id, child);
    assert_eq!(document.branch_head(branch).unwrap(), child);
}

#[test]
fn target_name_table_must_match_commit_revision() {
    let root = RevisionId::new(10);
    let branch = RevisionBranchId::new(10);
    let mut document = ExactTopologyDocument::new(
        root,
        BRepTopology::new(),
        ExactTopologyNameTable::new(root),
        RevisionMetadata::default(),
        branch,
        "main",
        ExactBRepValidationOptions::default(),
    )
    .unwrap();
    let edit = document.begin_edit(branch).unwrap();
    let error = edit
        .commit(
            &mut document,
            RevisionId::new(11),
            ExactTopologyNameTable::new(RevisionId::new(99)),
            ExactTopologyMigration::new(root, RevisionId::new(11)),
            RevisionMetadata::default(),
        )
        .unwrap_err();
    assert!(matches!(
        error,
        ExactTopologyDocumentError::NameRevisionMismatch { .. }
    ));
}
