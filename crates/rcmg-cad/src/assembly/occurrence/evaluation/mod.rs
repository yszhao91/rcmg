//! occurrence 路径展开、配置解析和世界位姿求值快照。

mod cache;
mod snapshot;
mod types;

pub use snapshot::EvaluatedOccurrenceSnapshot;
pub use types::{EvaluatedOccurrence, OccurrenceEvaluationError};
pub use cache::{
    OccurrenceEvaluationCache, OccurrenceEvaluationCacheError,
    OccurrenceEvaluationCacheKey,
};
