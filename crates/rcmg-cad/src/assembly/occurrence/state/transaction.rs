use super::super::AssemblyOccurrenceDag;
use super::{
    OccurrenceStateStatistics, OccurrenceStateStore, OccurrenceStateValidationReport,
};

/// occurrence 状态事务提交失败。
#[derive(Debug, Clone)]
pub enum OccurrenceStateCommitError {
    /// 工作副本包含悬空引用或配置图错误。
    InvalidState(OccurrenceStateValidationReport),
}

/// occurrence 状态事务提交报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceStateCommitReport {
    /// 提交前规模。
    pub before: OccurrenceStateStatistics,
    /// 提交后规模。
    pub after: OccurrenceStateStatistics,
}

/// 基于完整快照的原子 occurrence 状态事务。
///
/// 当前实现优先保证失败回滚和接口稳定，后续可在不改变调用者的情况下替换为持久映射。
pub struct OccurrenceStateTransaction<'a> {
    target: &'a mut OccurrenceStateStore,
    working: OccurrenceStateStore,
}

impl<'a> OccurrenceStateTransaction<'a> {
    /// 从目标状态创建隔离工作副本。
    pub fn begin(target: &'a mut OccurrenceStateStore) -> Self {
        Self {
            working: target.clone(),
            target,
        }
    }

    /// 只读访问工作副本。
    pub fn state(&self) -> &OccurrenceStateStore {
        &self.working
    }

    /// 编辑隔离工作副本。
    pub fn state_mut(&mut self) -> &mut OccurrenceStateStore {
        &mut self.working
    }

    /// 验证并原子替换目标状态。
    pub fn commit(
        self,
        dag: &AssemblyOccurrenceDag,
    ) -> Result<OccurrenceStateCommitReport, OccurrenceStateCommitError> {
        let validation = self.working.validate(dag);
        if !validation.is_valid() {
            return Err(OccurrenceStateCommitError::InvalidState(validation));
        }
        let before = self.target.statistics();
        let after = self.working.statistics();
        *self.target = self.working;
        Ok(OccurrenceStateCommitReport { before, after })
    }
}
