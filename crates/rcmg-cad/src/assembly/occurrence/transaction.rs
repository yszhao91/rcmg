use super::{
    dag::AssemblyOccurrenceDag,
    types::OccurrenceDagStatistics,
    validation::OccurrenceValidationReport,
};

/// occurrence DAG 事务提交错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OccurrenceDagCommitError {
    /// 暂存 DAG 未通过完整验证。
    InvalidDag(OccurrenceValidationReport),
}

/// occurrence DAG 原子提交报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceDagCommitReport {
    /// 提交前统计。
    pub before: OccurrenceDagStatistics,
    /// 提交后统计。
    pub after: OccurrenceDagStatistics,
}

/// 事务开始时完整克隆目标的急切快照事务。
pub struct OccurrenceDagTransaction<'a> {
    target: &'a mut AssemblyOccurrenceDag,
    staged: AssemblyOccurrenceDag,
}

impl AssemblyOccurrenceDag {
    /// 创建多步装配结构编辑事务。
    pub fn transaction(&mut self) -> OccurrenceDagTransaction<'_> {
        let staged = self.clone();
        OccurrenceDagTransaction { target: self, staged }
    }
}

impl OccurrenceDagTransaction<'_> {
    /// 只读查看暂存 DAG。
    pub fn staged(&self) -> &AssemblyOccurrenceDag {
        &self.staged
    }

    /// 编辑暂存 DAG。
    pub fn staged_mut(&mut self) -> &mut AssemblyOccurrenceDag {
        &mut self.staged
    }

    /// 完整验证后原子替换目标 DAG。
    pub fn commit(self) -> Result<OccurrenceDagCommitReport, OccurrenceDagCommitError> {
        let validation = self.staged.validate();
        if !validation.is_valid() {
            return Err(OccurrenceDagCommitError::InvalidDag(validation));
        }
        let before = self.target.statistics();
        let after = self.staged.statistics();
        *self.target = self.staged;
        Ok(OccurrenceDagCommitReport { before, after })
    }
}
