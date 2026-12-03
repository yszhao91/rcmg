use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use super::{
    ExactLineageRelation as Relation, ExactMigrationCompositionError as Error,
    ExactPersistentSubshapeId, ExactSubshapeLineage, ExactTopologyMigration,
    ExactTopologyNameTable,
};

impl ExactTopologyMigration {
    /// 组合连续两段迁移，得到从第一段来源到第二段目标的直接迁移图。
    pub fn compose(
        first: &Self,
        second: &Self,
        source: &ExactTopologyNameTable,
        middle: &ExactTopologyNameTable,
        target: &ExactTopologyNameTable,
    ) -> Result<Self, Error> {
        if first.target_revision != second.source_revision {
            return Err(Error::RevisionBoundary {
                first_target: first.target_revision,
                second_source: second.source_revision,
            });
        }
        let first_report = first.validate(source, middle);
        if !first_report.is_valid() {
            return Err(Error::InvalidFirst(first_report));
        }
        let second_report = second.validate(middle, target);
        if !second_report.is_valid() {
            return Err(Error::InvalidSecond(second_report));
        }
        let second_map = second.functional_map();
        let mut functional = BTreeMap::new();
        for (origin, middle_results) in first.functional_map() {
            let mut final_results = Vec::new();
            for middle_id in middle_results {
                if let Some(values) = second_map.get(&middle_id) {
                    final_results.extend(values.iter().cloned());
                }
            }
            final_results.sort();
            final_results.dedup();
            functional.insert(origin, final_results);
        }
        let mut generated = Vec::new();
        for record in &first.records {
            if record.relation == Relation::Generated {
                for middle_id in &record.results {
                    if let Some(values) = second_map.get(middle_id) {
                        generated.extend(values.iter().cloned());
                    }
                }
            }
        }
        for record in &second.records {
            if record.relation == Relation::Generated {
                generated.extend(record.results.iter().cloned());
            }
        }
        generated.sort();
        generated.dedup();
        let records = normalized_records(functional, generated, source);
        let composed = Self {
            source_revision: first.source_revision,
            target_revision: second.target_revision,
            records,
        };
        let report = composed.validate(source, target);
        if !report.is_valid() {
            return Err(Error::InvalidComposition(report));
        }
        Ok(composed)
    }
}

pub(super) fn normalized_records(
    functional: BTreeMap<ExactPersistentSubshapeId, Vec<ExactPersistentSubshapeId>>,
    generated: Vec<ExactPersistentSubshapeId>,
    source: &ExactTopologyNameTable,
) -> Vec<ExactSubshapeLineage> {
    let mut records = Vec::new();
    let mut singles: BTreeMap<ExactPersistentSubshapeId, Vec<ExactPersistentSubshapeId>> =
        BTreeMap::new();
    for (origin, results) in functional {
        if results.is_empty() {
            records.push(ExactSubshapeLineage {
                sources: alloc::vec![origin],
                results,
                relation: Relation::Deleted,
            });
        } else if results.len() > 1 {
            records.push(ExactSubshapeLineage {
                sources: alloc::vec![origin],
                results,
                relation: Relation::Split,
            });
        } else {
            singles.entry(results[0].clone()).or_default().push(origin);
        }
    }
    for (result, sources) in singles {
        let relation = if sources.len() > 1 {
            Relation::Merged
        } else if sources[0] == result {
            Relation::Preserved
        } else {
            Relation::Modified
        };
        records.push(ExactSubshapeLineage {
            sources,
            results: alloc::vec![result],
            relation,
        });
    }
    let reachable: BTreeSet<_> = records
        .iter()
        .flat_map(|record| record.results.iter().cloned())
        .collect();
    let generated: Vec<_> = generated
        .into_iter()
        .filter(|id| !reachable.contains(id))
        .collect();
    if !generated.is_empty() {
        records.push(ExactSubshapeLineage {
            sources: Vec::new(),
            results: generated,
            relation: Relation::Generated,
        });
    }
    let covered: BTreeSet<_> = records
        .iter()
        .flat_map(|record| record.sources.iter().cloned())
        .collect();
    for (id, _) in source.iter() {
        if !covered.contains(id) {
            records.push(ExactSubshapeLineage {
                sources: alloc::vec![id.clone()],
                results: Vec::new(),
                relation: Relation::Deleted,
            });
        }
    }
    records.sort_by(|a, b| {
        a.sources
            .first()
            .cmp(&b.sources.first())
            .then_with(|| a.results.first().cmp(&b.results.first()))
    });
    records
}
