use alloc::{string::String, sync::Arc};

use super::*;
use crate::revision::RevisionId;

fn cache(max_entries: usize) -> RevisionDerivedCache<u32, &'static str, String> {
    RevisionDerivedCache::new(RevisionCachePolicy::new(100, max_entries))
}

#[test]
fn dependency_invalidation_removes_only_affected_entries() {
    let revision = RevisionId::new(1);
    let mut cache = cache(10);
    cache
        .insert(revision, 1, "mesh".into(), ["body"], 5)
        .unwrap();
    cache
        .insert(revision, 2, "bom".into(), ["assembly"], 7)
        .unwrap();

    let report = cache.invalidate_dependencies(revision, ["body"]);
    assert_eq!(
        report.removed,
        alloc::vec![RevisionCacheAddress {
            revision_id: revision,
            key: 1,
        }]
    );
    assert!(cache.peek(revision, &1).is_none());
    assert!(cache.peek(revision, &2).is_some());
}

#[test]
fn promotion_reuses_arc_when_dependencies_are_unchanged() {
    let parent = RevisionId::new(1);
    let child = RevisionId::new(2);
    let mut cache = cache(10);
    cache
        .insert(parent, 1, "mesh".into(), ["geometry"], 5)
        .unwrap();
    let before = cache.peek(parent, &1).unwrap();

    let report = cache.promote_revision(parent, child, ["display"]).unwrap();
    let after = cache.peek(child, &1).unwrap();
    assert_eq!(report.promoted.len(), 1);
    assert!(Arc::ptr_eq(&before, &after));
}

#[test]
fn promotion_skips_changed_dependency() {
    let parent = RevisionId::new(1);
    let child = RevisionId::new(2);
    let mut cache = cache(10);
    cache
        .insert(parent, 7, "solve".into(), ["constraint"], 4)
        .unwrap();

    let report = cache
        .promote_revision(parent, child, ["constraint"])
        .unwrap();
    assert_eq!(report.invalidated.len(), 1);
    assert!(cache.peek(child, &7).is_none());
}

#[test]
fn logical_lru_eviction_is_deterministic() {
    let revision = RevisionId::new(1);
    let mut cache = cache(2);
    cache.insert(revision, 1, "a".into(), ["a"], 1).unwrap();
    cache.insert(revision, 2, "b".into(), ["b"], 1).unwrap();
    cache.get(revision, &1);
    let report = cache.insert(revision, 3, "c".into(), ["c"], 1).unwrap();

    assert_eq!(
        report.evicted,
        alloc::vec![RevisionCacheAddress {
            revision_id: revision,
            key: 2,
        }]
    );
}

#[test]
fn replacing_entry_rebuilds_dependency_index() {
    let revision = RevisionId::new(1);
    let mut cache = cache(10);
    cache.insert(revision, 1, "old".into(), ["old"], 1).unwrap();
    let report = cache.insert(revision, 1, "new".into(), ["new"], 1).unwrap();
    assert!(report.replaced);
    assert!(
        cache
            .invalidate_dependencies(revision, ["old"])
            .removed
            .is_empty()
    );
    assert_eq!(
        cache
            .invalidate_dependencies(revision, ["new"])
            .removed
            .len(),
        1
    );
}
