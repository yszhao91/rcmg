use super::{AdaptiveBoundsError, AdaptiveBoundsIndex, BoundsBackendMutation};
use crate::AABB;

impl<I: Ord + Clone + 'static> AdaptiveBoundsIndex<I> {
    /// 插入稳定 ID。
    pub fn insert(&mut self, id: I, bounds: AABB) -> Result<(), AdaptiveBoundsError> {
        if self.entries.contains_key(&id) {
            return Err(AdaptiveBoundsError::DuplicateId);
        }
        if matches!(
            self.backend.insert(&id, bounds)?,
            BoundsBackendMutation::RebuildRequired
        ) {
            let mut replacement = self.entries.clone();
            replacement.insert(id, bounds);
            self.backend = self.rebuild_from(&replacement)?;
            self.entries = replacement;
            return Ok(());
        }
        self.entries.insert(id, bounds);
        Ok(())
    }
    /// 更新已有稳定 ID 的包围盒。
    pub fn update(&mut self, id: &I, bounds: AABB) -> Result<(), AdaptiveBoundsError> {
        if !self.entries.contains_key(id) {
            return Err(AdaptiveBoundsError::MissingId);
        }
        let mut replacement = self.entries.clone();
        replacement.insert(id.clone(), bounds);
        if matches!(
            self.backend
                .update(id, bounds, &replacement, self.plan.update)?,
            BoundsBackendMutation::RebuildRequired
        ) {
            self.backend = self.rebuild_from(&replacement)?;
        }
        self.entries = replacement;
        Ok(())
    }
    /// 删除稳定 ID。
    pub fn remove(&mut self, id: &I) -> Result<bool, AdaptiveBoundsError> {
        if !self.entries.contains_key(id) {
            return Ok(false);
        }
        if matches!(
            self.backend.remove(id)?,
            BoundsBackendMutation::RebuildRequired
        ) {
            let mut replacement = self.entries.clone();
            replacement.remove(id);
            self.backend = self.rebuild_from(&replacement)?;
            self.entries = replacement;
            return Ok(true);
        }
        self.entries.remove(id);
        Ok(true)
    }
    /// 清空条目但保留计划和配置。
    pub fn clear(&mut self) -> Result<(), AdaptiveBoundsError> {
        if matches!(
            self.backend.clear()?,
            BoundsBackendMutation::RebuildRequired
        ) {
            let empty = Default::default();
            self.backend = self.rebuild_from(&empty)?;
        }
        self.entries.clear();
        Ok(())
    }
}
