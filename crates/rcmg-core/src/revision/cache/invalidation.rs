use alloc::collections::BTreeSet;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::super::RevisionId;
use super::{
    RevisionCacheAddress, RevisionCacheError, RevisionCacheInvalidationReport,
    RevisionCachePromotionReport, RevisionDerivedCache,
};

impl<K: Ord + Clone, D: Ord + Clone, V> RevisionDerivedCache<K, D, V> {
    /// 按完整源依赖精确移除当前 revision 的派生条目。
    pub fn invalidate_dependencies(
        &mut self,
        revision_id: RevisionId,
        changed: impl IntoIterator<Item = D>,
    ) -> RevisionCacheInvalidationReport<K> {
        let mut addresses = BTreeSet::new();
        for dependency in changed {
            if let Some(keys) = self.dependency_index.get(&(revision_id, dependency)) {
                addresses.extend(
                    keys.iter()
                        .cloned()
                        .map(|key| RevisionCacheAddress { revision_id, key }),
                );
            }
        }
        let mut removed = Vec::new();
        let mut released_weight: usize = 0;
        for address in addresses {
            if let Some(entry) = self.remove_address(&address) {
                released_weight = released_weight.saturating_add(entry.weight);
                removed.push(address);
            }
        }
        RevisionCacheInvalidationReport {
            removed,
            released_weight,
        }
    }

    /// 删除一个 revision 的全部派生值。
    pub fn remove_revision(
        &mut self,
        revision_id: RevisionId,
    ) -> RevisionCacheInvalidationReport<K> {
        let addresses: Vec<_> = self
            .entries
            .keys()
            .filter(|address| address.revision_id == revision_id)
            .cloned()
            .collect();
        let mut removed = Vec::new();
        let mut released_weight: usize = 0;
        for address in addresses {
            if let Some(entry) = self.remove_address(&address) {
                released_weight = released_weight.saturating_add(entry.weight);
                removed.push(address);
            }
        }
        RevisionCacheInvalidationReport {
            removed,
            released_weight,
        }
    }

    /// 将未受变化依赖影响的父 revision 条目零拷贝晋升到子 revision。
    pub fn promote_revision(
        &mut self,
        parent_revision: RevisionId,
        child_revision: RevisionId,
        changed: impl IntoIterator<Item = D>,
    ) -> Result<RevisionCachePromotionReport<K>, RevisionCacheError> {
        if parent_revision == child_revision {
            return Err(RevisionCacheError::SameRevisionPromotion(parent_revision));
        }
        let changed: BTreeSet<D> = changed.into_iter().collect();
        let candidates: Vec<_> = self
            .entries
            .iter()
            .filter(|(address, _)| address.revision_id == parent_revision)
            .map(|(address, entry)| {
                (
                    address.key.clone(),
                    Arc::clone(&entry.value),
                    entry.dependencies.clone(),
                    entry.weight,
                )
            })
            .collect();
        let mut report = RevisionCachePromotionReport {
            promoted: Vec::new(),
            invalidated: Vec::new(),
            existing: Vec::new(),
            evicted: Vec::new(),
        };
        for (key, value, dependencies, weight) in candidates {
            let parent_address = RevisionCacheAddress {
                revision_id: parent_revision,
                key: key.clone(),
            };
            let child_address = RevisionCacheAddress {
                revision_id: child_revision,
                key: key.clone(),
            };
            if !dependencies.is_disjoint(&changed) {
                report.invalidated.push(parent_address);
                continue;
            }
            if self.entries.contains_key(&child_address) {
                report.existing.push(child_address);
                continue;
            }
            let insertion = self.insert_arc(child_revision, key, value, dependencies, weight)?;
            report.promoted.push(child_address);
            report.evicted.extend(insertion.evicted);
        }
        Ok(report)
    }
}
