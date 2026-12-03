use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::super::RevisionId;
use super::{
    RevisionCacheAddress, RevisionCacheEntryMetadata, RevisionCacheError,
    RevisionCacheInsertReport, RevisionCachePolicy, RevisionCacheStatistics,
};

pub(super) struct CacheEntry<D, V> {
    pub(super) value: Arc<V>,
    pub(super) dependencies: BTreeSet<D>,
    pub(super) weight: usize,
    pub(super) last_access: u64,
}

/// 按 revision 隔离、按依赖精确失效的派生缓存。
pub struct RevisionDerivedCache<K, D, V> {
    pub(super) policy: RevisionCachePolicy,
    pub(super) entries: BTreeMap<RevisionCacheAddress<K>, CacheEntry<D, V>>,
    pub(super) dependency_index: BTreeMap<(RevisionId, D), BTreeSet<K>>,
    pub(super) total_weight: usize,
    pub(super) logical_clock: u64,
    pub(super) hit_count: u64,
    pub(super) miss_count: u64,
}

impl<K: Ord + Clone, D: Ord + Clone, V> RevisionDerivedCache<K, D, V> {
    /// 创建空缓存。
    pub fn new(policy: RevisionCachePolicy) -> Self {
        Self {
            policy,
            entries: BTreeMap::new(),
            dependency_index: BTreeMap::new(),
            total_weight: 0,
            logical_clock: 0,
            hit_count: 0,
            miss_count: 0,
        }
    }

    /// 查询并更新逻辑最近访问序号。
    pub fn get(&mut self, revision_id: RevisionId, key: &K) -> Option<Arc<V>> {
        self.logical_clock = self.logical_clock.saturating_add(1);
        let address = RevisionCacheAddress {
            revision_id,
            key: key.clone(),
        };
        match self.entries.get_mut(&address) {
            Some(entry) => {
                self.hit_count = self.hit_count.saturating_add(1);
                entry.last_access = self.logical_clock;
                Some(Arc::clone(&entry.value))
            }
            None => {
                self.miss_count = self.miss_count.saturating_add(1);
                None
            }
        }
    }

    /// 只读查询，不改变命中统计和淘汰顺序。
    pub fn peek(&self, revision_id: RevisionId, key: &K) -> Option<Arc<V>> {
        let address = RevisionCacheAddress {
            revision_id,
            key: key.clone(),
        };
        self.entries
            .get(&address)
            .map(|entry| Arc::clone(&entry.value))
    }

    /// 查询条目元数据。
    pub fn metadata(
        &self,
        revision_id: RevisionId,
        key: &K,
    ) -> Option<RevisionCacheEntryMetadata<D>> {
        let address = RevisionCacheAddress {
            revision_id,
            key: key.clone(),
        };
        self.entries
            .get(&address)
            .map(|entry| RevisionCacheEntryMetadata {
                dependencies: entry
                    .dependencies
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .into(),
                weight: entry.weight,
                last_access: entry.last_access,
            })
    }

    /// 插入派生值及其完整依赖闭包。
    pub fn insert(
        &mut self,
        revision_id: RevisionId,
        key: K,
        value: V,
        dependencies: impl IntoIterator<Item = D>,
        weight: usize,
    ) -> Result<RevisionCacheInsertReport<K>, RevisionCacheError> {
        self.insert_arc(
            revision_id,
            key,
            Arc::new(value),
            dependencies.into_iter().collect(),
            weight,
        )
    }

    /// 插入已经由调用方共享的派生值，不复制大型结果。
    pub fn insert_shared(
        &mut self,
        revision_id: RevisionId,
        key: K,
        value: Arc<V>,
        dependencies: impl IntoIterator<Item = D>,
        weight: usize,
    ) -> Result<RevisionCacheInsertReport<K>, RevisionCacheError> {
        self.insert_arc(
            revision_id,
            key,
            value,
            dependencies.into_iter().collect(),
            weight,
        )
    }

    /// 删除指定条目。
    pub fn remove(&mut self, revision_id: RevisionId, key: &K) -> bool {
        let address = RevisionCacheAddress {
            revision_id,
            key: key.clone(),
        };
        self.remove_address(&address).is_some()
    }

    /// 更新预算并立即执行确定性淘汰。
    pub fn set_policy(&mut self, policy: RevisionCachePolicy) -> Vec<RevisionCacheAddress<K>> {
        self.policy = policy;
        self.evict_to_budget()
    }

    /// 返回缓存规模和累计命中统计。
    pub fn statistics(&self) -> RevisionCacheStatistics {
        RevisionCacheStatistics {
            entry_count: self.entries.len(),
            total_weight: self.total_weight,
            hit_count: self.hit_count,
            miss_count: self.miss_count,
        }
    }

    pub(super) fn insert_arc(
        &mut self,
        revision_id: RevisionId,
        key: K,
        value: Arc<V>,
        dependencies: BTreeSet<D>,
        weight: usize,
    ) -> Result<RevisionCacheInsertReport<K>, RevisionCacheError> {
        if self.policy.max_entries == 0 {
            return Err(RevisionCacheError::ZeroEntryBudget);
        }
        if weight > self.policy.max_weight {
            return Err(RevisionCacheError::EntryExceedsWeightBudget {
                weight,
                budget: self.policy.max_weight,
            });
        }
        let address = RevisionCacheAddress { revision_id, key };
        let replaced = self.remove_address(&address).is_some();
        self.logical_clock = self.logical_clock.saturating_add(1);
        for dependency in &dependencies {
            self.dependency_index
                .entry((revision_id, dependency.clone()))
                .or_default()
                .insert(address.key.clone());
        }
        self.total_weight = self.total_weight.saturating_add(weight);
        self.entries.insert(
            address,
            CacheEntry {
                value,
                dependencies,
                weight,
                last_access: self.logical_clock,
            },
        );
        Ok(RevisionCacheInsertReport {
            replaced,
            evicted: self.evict_to_budget(),
        })
    }

    pub(super) fn remove_address(
        &mut self,
        address: &RevisionCacheAddress<K>,
    ) -> Option<CacheEntry<D, V>> {
        let entry = self.entries.remove(address)?;
        self.total_weight = self.total_weight.saturating_sub(entry.weight);
        for dependency in &entry.dependencies {
            let index_key = (address.revision_id, dependency.clone());
            if let Some(keys) = self.dependency_index.get_mut(&index_key) {
                keys.remove(&address.key);
                if keys.is_empty() {
                    self.dependency_index.remove(&index_key);
                }
            }
        }
        Some(entry)
    }

    pub(super) fn evict_to_budget(&mut self) -> Vec<RevisionCacheAddress<K>> {
        let mut evicted = Vec::new();
        while self.entries.len() > self.policy.max_entries
            || self.total_weight > self.policy.max_weight
        {
            let candidate = self
                .entries
                .iter()
                .min_by_key(|(address, entry)| {
                    (entry.last_access, address.revision_id, &address.key)
                })
                .map(|(address, _)| address.clone());
            let Some(address) = candidate else { break };
            self.remove_address(&address);
            evicted.push(address);
        }
        evicted
    }
}
