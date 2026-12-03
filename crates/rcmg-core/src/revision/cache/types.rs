use alloc::sync::Arc;
use alloc::vec::Vec;

use super::super::RevisionId;

/// revision 和领域缓存键组成的稳定地址。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RevisionCacheAddress<K> {
    /// 来源 revision。
    pub revision_id: RevisionId,
    /// 领域缓存键。
    pub key: K,
}

/// 派生缓存预算策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevisionCachePolicy {
    /// 允许的最大抽象权重。
    pub max_weight: usize,
    /// 允许的最大条目数量。
    pub max_entries: usize,
}

impl RevisionCachePolicy {
    /// 创建缓存策略。
    pub const fn new(max_weight: usize, max_entries: usize) -> Self {
        Self {
            max_weight,
            max_entries,
        }
    }
}

/// 缓存操作错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevisionCacheError {
    /// 单个条目超过总权重预算。
    EntryExceedsWeightBudget {
        /// 条目权重。
        weight: usize,
        /// 总预算。
        budget: usize,
    },
    /// 策略不允许保存任何条目。
    ZeroEntryBudget,
    /// 父 revision 与子 revision 相同。
    SameRevisionPromotion(RevisionId),
}

/// 不暴露缓存值的条目元数据。
#[derive(Debug, Clone)]
pub struct RevisionCacheEntryMetadata<D> {
    /// 完整源依赖集合。
    pub dependencies: Arc<[D]>,
    /// 抽象权重。
    pub weight: usize,
    /// 确定性逻辑访问序号。
    pub last_access: u64,
}

/// 插入条目后的报告。
#[derive(Debug, Clone)]
pub struct RevisionCacheInsertReport<K> {
    /// 是否替换了相同地址的旧条目。
    pub replaced: bool,
    /// 因预算被淘汰的稳定地址。
    pub evicted: Vec<RevisionCacheAddress<K>>,
}

/// 精确依赖失效报告。
#[derive(Debug, Clone)]
pub struct RevisionCacheInvalidationReport<K> {
    /// 被移除条目的稳定地址。
    pub removed: Vec<RevisionCacheAddress<K>>,
    /// 释放的抽象权重。
    pub released_weight: usize,
}

/// 父子 revision 缓存晋升报告。
#[derive(Debug, Clone)]
pub struct RevisionCachePromotionReport<K> {
    /// 零拷贝共享到子 revision 的条目地址。
    pub promoted: Vec<RevisionCacheAddress<K>>,
    /// 因依赖变化而跳过的父 revision 条目地址。
    pub invalidated: Vec<RevisionCacheAddress<K>>,
    /// 子 revision 已存在同键条目，因此未覆盖的地址。
    pub existing: Vec<RevisionCacheAddress<K>>,
    /// 晋升过程中因预算淘汰的地址。
    pub evicted: Vec<RevisionCacheAddress<K>>,
}

/// 缓存规模和命中统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RevisionCacheStatistics {
    /// 当前条目数量。
    pub entry_count: usize,
    /// 当前抽象权重。
    pub total_weight: usize,
    /// 成功读取次数。
    pub hit_count: u64,
    /// 未命中次数。
    pub miss_count: u64,
}
