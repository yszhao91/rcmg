use alloc::sync::Arc;
use core::mem::size_of;
use rcmg_core::{
    RevisionCacheError, RevisionCacheInvalidationReport, RevisionCachePolicy,
    RevisionCachePromotionReport, RevisionCacheStatistics, RevisionDerivedCache,
    RevisionId,
};
use rcmg_geometry::CoordinateSystem;

use super::super::versioned::{
    OccurrenceRevisionAspect, VersionedOccurrenceDocument, VersionedOccurrenceError,
};
use super::{EvaluatedOccurrence, EvaluatedOccurrenceSnapshot, OccurrenceEvaluationError};

/// occurrence 求值缓存键；后续可扩展为子装配分块和 LOD。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OccurrenceEvaluationCacheKey {
    /// 根装配内部坐标系中的完整求值快照。
    FullAssembly,
}

/// occurrence 求值缓存操作错误。
#[derive(Debug, Clone)]
pub enum OccurrenceEvaluationCacheError {
    /// 版本化文档访问失败。
    Versioned(VersionedOccurrenceError),
    /// occurrence 求值失败。
    Evaluation(OccurrenceEvaluationError),
    /// 通用 revision 缓存失败。
    Cache(RevisionCacheError),
    /// 根 revision 没有主父，不能执行晋升。
    MissingPrimaryParent(RevisionId),
}

impl From<VersionedOccurrenceError> for OccurrenceEvaluationCacheError {
    fn from(value: VersionedOccurrenceError) -> Self {
        Self::Versioned(value)
    }
}

impl From<OccurrenceEvaluationError> for OccurrenceEvaluationCacheError {
    fn from(value: OccurrenceEvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

impl From<RevisionCacheError> for OccurrenceEvaluationCacheError {
    fn from(value: RevisionCacheError) -> Self {
        Self::Cache(value)
    }
}

/// revision 定址的装配路径求值缓存。
pub struct OccurrenceEvaluationCache {
    cache: RevisionDerivedCache<
        OccurrenceEvaluationCacheKey,
        OccurrenceRevisionAspect,
        EvaluatedOccurrenceSnapshot,
    >,
}

impl OccurrenceEvaluationCache {
    /// 创建带确定性预算策略的求值缓存。
    pub fn new(policy: RevisionCachePolicy) -> Self {
        Self { cache: RevisionDerivedCache::new(policy) }
    }

    /// 命中时直接共享快照，未命中时从版本化文档重新求值。
    pub fn get_or_evaluate(
        &mut self,
        document: &VersionedOccurrenceDocument,
        revision_id: RevisionId,
    ) -> Result<Arc<EvaluatedOccurrenceSnapshot>, OccurrenceEvaluationCacheError> {
        let key = OccurrenceEvaluationCacheKey::FullAssembly;
        if let Some(snapshot) = self.cache.get(revision_id, &key) {
            return Ok(snapshot);
        }
        let source = document.snapshot(revision_id)?;
        let evaluated = Arc::new(EvaluatedOccurrenceSnapshot::from_versioned(
            source.as_ref(),
            CoordinateSystem::identity(),
        )?);
        let weight = estimated_weight(evaluated.as_ref());
        self.cache.insert_shared(
            revision_id,
            key,
            Arc::clone(&evaluated),
            evaluation_dependencies(),
            weight,
        )?;
        Ok(evaluated)
    }

    /// 根据子 revision 的变化清单晋升主父缓存。
    pub fn promote_from_primary(
        &mut self,
        document: &VersionedOccurrenceDocument,
        child_revision: RevisionId,
    ) -> Result<RevisionCachePromotionReport<OccurrenceEvaluationCacheKey>, OccurrenceEvaluationCacheError> {
        let parent = document.primary_parent(child_revision)?
            .ok_or(OccurrenceEvaluationCacheError::MissingPrimaryParent(child_revision))?;
        let child = document.snapshot(child_revision)?;
        Ok(self.cache.promote_revision(
            parent,
            child_revision,
            child.changes_from_primary_parent().iter(),
        )?)
    }

    /// 删除一个 revision 的全部求值派生数据。
    pub fn remove_revision(
        &mut self,
        revision_id: RevisionId,
    ) -> RevisionCacheInvalidationReport<OccurrenceEvaluationCacheKey> {
        self.cache.remove_revision(revision_id)
    }

    /// 返回缓存规模和命中统计。
    pub fn statistics(&self) -> RevisionCacheStatistics {
        self.cache.statistics()
    }
}

fn evaluation_dependencies() -> [OccurrenceRevisionAspect; 7] {
    [
        OccurrenceRevisionAspect::All,
        OccurrenceRevisionAspect::Structure,
        OccurrenceRevisionAspect::Transform,
        OccurrenceRevisionAspect::Participation,
        OccurrenceRevisionAspect::Display,
        OccurrenceRevisionAspect::Configuration,
        OccurrenceRevisionAspect::Properties,
    ]
}

fn estimated_weight(snapshot: &EvaluatedOccurrenceSnapshot) -> usize {
    size_of::<EvaluatedOccurrenceSnapshot>()
        .saturating_add(snapshot.len().saturating_mul(size_of::<EvaluatedOccurrence>()))
        .max(1)
}
