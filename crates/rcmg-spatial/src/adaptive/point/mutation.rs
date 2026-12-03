use rcmg_core::XYZ;

use super::{AdaptivePointError, AdaptivePointIndex, PointBackendMutation, validate_point};

impl<I: Ord + Clone + 'static> AdaptivePointIndex<I> {
    /// 插入稳定 ID；KD-tree 重建平衡树，网格执行增量更新。
    pub fn insert(&mut self, id: I, point: XYZ<f32>) -> Result<(), AdaptivePointError> {
        validate_point(point)?;
        if self.entries.contains_key(&id) {
            return Err(AdaptivePointError::DuplicateId);
        }
        match self.backend.insert(&id, point)? {
            PointBackendMutation::RebuildRequired => {
                let mut replacement = self.entries.clone();
                replacement.insert(id, point);
                self.backend = self.rebuild_from(&replacement)?;
                self.entries = replacement;
            }
            PointBackendMutation::Applied => {
                self.entries.insert(id, point);
            }
        }
        Ok(())
    }

    /// 更新已有稳定 ID 的点位置。
    pub fn update(&mut self, id: &I, point: XYZ<f32>) -> Result<(), AdaptivePointError> {
        validate_point(point)?;
        if !self.entries.contains_key(id) {
            return Err(AdaptivePointError::MissingId);
        }
        match self.backend.update(id, point)? {
            PointBackendMutation::RebuildRequired => {
                let mut replacement = self.entries.clone();
                replacement.insert(id.clone(), point);
                self.backend = self.rebuild_from(&replacement)?;
                self.entries = replacement;
            }
            PointBackendMutation::Applied => {
                self.entries.insert(id.clone(), point);
            }
        }
        Ok(())
    }

    /// 删除稳定 ID，返回是否实际删除。
    pub fn remove(&mut self, id: &I) -> Result<bool, AdaptivePointError> {
        if !self.entries.contains_key(id) {
            return Ok(false);
        }
        match self.backend.remove(id)? {
            PointBackendMutation::RebuildRequired => {
                let mut replacement = self.entries.clone();
                replacement.remove(id);
                self.backend = self.rebuild_from(&replacement)?;
                self.entries = replacement;
            }
            PointBackendMutation::Applied => {
                self.entries.remove(id);
            }
        }
        Ok(true)
    }

    /// 清空条目但保留负载计划和后端参数。
    pub fn clear(&mut self) -> Result<(), AdaptivePointError> {
        if matches!(self.backend.clear()?, PointBackendMutation::RebuildRequired) {
            let empty = Default::default();
            self.backend = self.rebuild_from(&empty)?;
        }
        self.entries.clear();
        Ok(())
    }
}
