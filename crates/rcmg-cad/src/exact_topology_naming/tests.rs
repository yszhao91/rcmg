use rcmg_core::RevisionId;

use super::*;
use crate::{ExactSubshapeKind, ExactSubshapeReference, ExactSubshapeSignature};
use rcmg_core::XYZ;

fn id(name: &str, generation: u64) -> ExactPersistentSubshapeId {
    ExactPersistentSubshapeId::new("feature-a", name, generation, ExactSubshapeKind::Face)
}

fn reference(index: usize) -> ExactSubshapeReference {
    ExactSubshapeReference {
        kind: ExactSubshapeKind::Face,
        original_index: index,
        signature: ExactSubshapeSignature {
            anchor: XYZ::ZERO,
            measure: 1.0,
            geometry_tag: 1,
            adjacency_degree: 4,
        },
        tolerance: 1.0e-6,
    }
}

fn table(revision: u64, ids: &[ExactPersistentSubshapeId]) -> ExactTopologyNameTable {
    let mut table = ExactTopologyNameTable::new(RevisionId::new(revision));
    for (index, id) in ids.iter().cloned().enumerate() {
        table
            .insert(ExactNamedSubshape {
                id,
                reference: reference(index),
            })
            .unwrap();
    }
    table
}

#[test]
fn split_and_deleted_resolutions_are_explicit() {
    let source_id = id("wall", 0);
    let first = id("wall-a", 1);
    let second = id("wall-b", 1);
    let mut migration = ExactTopologyMigration::new(RevisionId::new(1), RevisionId::new(2));
    migration.push(ExactSubshapeLineage {
        sources: alloc::vec![source_id.clone()],
        results: alloc::vec![first.clone(), second.clone()],
        relation: ExactLineageRelation::Split,
    });
    assert_eq!(
        migration.migrate(&source_id),
        ExactMigrationResolution::Split(alloc::vec![first, second],)
    );
    assert_eq!(
        migration.migrate(&id("missing", 0)),
        ExactMigrationResolution::Missing
    );
}

#[test]
fn migration_validation_rejects_generation_regression() {
    let source_id = id("wall", 2);
    let target_id = id("wall", 1);
    let source = table(1, core::slice::from_ref(&source_id));
    let target = table(2, core::slice::from_ref(&target_id));
    let mut migration = ExactTopologyMigration::new(RevisionId::new(1), RevisionId::new(2));
    migration.push(ExactSubshapeLineage {
        sources: alloc::vec![source_id],
        results: alloc::vec![target_id],
        relation: ExactLineageRelation::Modified,
    });
    assert!(
        migration
            .validate(&source, &target)
            .issues
            .iter()
            .any(|issue| { issue.kind == ExactTopologyMigrationIssueKind::GenerationRegression })
    );
}

#[test]
fn migration_requires_complete_source_and_target_coverage() {
    let source_id = id("wall", 0);
    let target_id = id("wall", 1);
    let source = table(1, core::slice::from_ref(&source_id));
    let target = table(2, core::slice::from_ref(&target_id));
    let migration = ExactTopologyMigration::new(RevisionId::new(1), RevisionId::new(2));
    let report = migration.validate(&source, &target);
    assert!(report.issues.iter().any(|issue| matches!(
        issue.kind,
        ExactTopologyMigrationIssueKind::UnmappedSource(_)
    )));
    assert!(report.issues.iter().any(|issue| matches!(
        issue.kind,
        ExactTopologyMigrationIssueKind::UntrackedResult(_)
    )));
}
