use alloc::collections::{BTreeMap, BTreeSet};

use super::{
    ExactLineageRelation as Relation, ExactTopologyMigration, ExactTopologyMigrationIssue,
    ExactTopologyMigrationIssueKind as Kind, ExactTopologyMigrationValidationReport as Report,
    ExactTopologyNameTable,
};

pub(super) fn validate_migration(
    migration: &ExactTopologyMigration,
    source: &ExactTopologyNameTable,
    target: &ExactTopologyNameTable,
) -> Report {
    let mut report = Report::default();
    if migration.source_revision == migration.target_revision {
        push(&mut report, None, Kind::SameRevision);
    }
    if source.revision_id() != migration.source_revision {
        push(
            &mut report,
            None,
            Kind::SourceRevisionMismatch {
                expected: migration.source_revision,
                actual: source.revision_id(),
            },
        );
    }
    if target.revision_id() != migration.target_revision {
        push(
            &mut report,
            None,
            Kind::TargetRevisionMismatch {
                expected: migration.target_revision,
                actual: target.revision_id(),
            },
        );
    }
    let mut source_records = BTreeSet::new();
    let mut result_records: BTreeMap<_, Vec<(usize, Relation)>> = BTreeMap::new();
    for (index, record) in migration.records.iter().enumerate() {
        if !cardinality_valid(record.relation, record.sources.len(), record.results.len()) {
            push(&mut report, Some(index), Kind::InvalidCardinality);
        }
        for id in &record.sources {
            if source.get(id).is_none() {
                push(&mut report, Some(index), Kind::MissingSource(id.clone()));
            }
            if !source_records.insert(id.clone()) {
                push(&mut report, Some(index), Kind::DuplicateSource(id.clone()));
            }
        }
        for id in &record.results {
            if target.get(id).is_none() {
                push(&mut report, Some(index), Kind::MissingResult(id.clone()));
            }
            result_records
                .entry(id.clone())
                .or_default()
                .push((index, record.relation));
        }
        if record.sources.iter().any(|source_id| {
            record
                .results
                .iter()
                .any(|result_id| result_id.kind != source_id.kind)
        }) {
            push(&mut report, Some(index), Kind::KindMismatch);
        }
        if record.sources.iter().any(|source_id| {
            record
                .results
                .iter()
                .any(|result_id| result_id.generation < source_id.generation)
        }) {
            push(&mut report, Some(index), Kind::GenerationRegression);
        }
        if record.relation == Relation::Preserved
            && record.sources.first() != record.results.first()
        {
            push(&mut report, Some(index), Kind::PreservedIdentityChanged);
        }
    }
    for (id, records) in result_records {
        if records.len() > 1
            && records
                .iter()
                .any(|(_, relation)| *relation != Relation::Merged)
        {
            push(&mut report, Some(records[0].0), Kind::DuplicateResult(id));
        }
    }
    for (id, _) in source.iter() {
        if !source_records.contains(id) {
            push(&mut report, None, Kind::UnmappedSource(id.clone()));
        }
    }
    let tracked_results: BTreeSet<_> = migration
        .records
        .iter()
        .flat_map(|record| record.results.iter().cloned())
        .collect();
    for (id, _) in target.iter() {
        if !tracked_results.contains(id) {
            push(&mut report, None, Kind::UntrackedResult(id.clone()));
        }
    }
    report
}

fn cardinality_valid(relation: Relation, sources: usize, results: usize) -> bool {
    match relation {
        Relation::Preserved | Relation::Modified => sources == 1 && results == 1,
        Relation::Split => sources == 1 && results > 1,
        Relation::Merged => sources > 1 && results == 1,
        Relation::Generated => sources == 0 && results >= 1,
        Relation::Deleted => sources >= 1 && results == 0,
    }
}

fn push(report: &mut Report, record_index: Option<usize>, kind: Kind) {
    report
        .issues
        .push(ExactTopologyMigrationIssue { record_index, kind });
}
