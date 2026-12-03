//! revision 定址的派生值缓存。
//!
//! 缓存不拥有权威模型。条目必须声明完整源依赖，才能安全晋升到子 revision。

mod invalidation;
mod store;
mod types;

pub use store::RevisionDerivedCache;
pub use types::{
    RevisionCacheAddress, RevisionCacheEntryMetadata, RevisionCacheError,
    RevisionCacheInsertReport, RevisionCacheInvalidationReport, RevisionCachePolicy,
    RevisionCachePromotionReport, RevisionCacheStatistics,
};

#[cfg(test)]
mod tests;
