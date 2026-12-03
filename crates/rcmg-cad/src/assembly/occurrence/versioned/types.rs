use alloc::collections::BTreeSet;
use alloc::sync::Arc;
use rcmg_core::{
    RevisionBranchId, RevisionError, RevisionId, RevisionStatistics,
};

use super::super::{AssemblyOccurrenceDag, OccurrenceValidationReport};
use super::super::state::{OccurrenceStateStore, OccurrenceStateValidationReport};

/// 一个 revision 中不可分割的装配结构和实例状态快照。
#[derive(Debug, Clone)]
pub struct VersionedOccurrenceSnapshot {
    structure: Arc<AssemblyOccurrenceDag>,
    state: Arc<OccurrenceStateStore>,
    changes_from_primary_parent: OccurrenceRevisionChangeSet,
}

impl VersionedOccurrenceSnapshot {
    /// 从已验证的领域值创建快照。
    pub(super) fn new(
        structure: AssemblyOccurrenceDag,
        state: OccurrenceStateStore,
        changes_from_primary_parent: OccurrenceRevisionChangeSet,
    ) -> Self {
        Self {
            structure: Arc::new(structure),
            state: Arc::new(state),
            changes_from_primary_parent,
        }
    }

    /// 借用 occurrence 权威结构。
    pub fn structure(&self) -> &AssemblyOccurrenceDag {
        self.structure.as_ref()
    }

    /// 借用 occurrence 实例状态。
    pub fn state(&self) -> &OccurrenceStateStore {
        self.state.as_ref()
    }

    /// 返回相对主父 revision 的领域变化清单。
    pub fn changes_from_primary_parent(&self) -> &OccurrenceRevisionChangeSet {
        &self.changes_from_primary_parent
    }
}

/// occurrence 派生结果可声明依赖的领域变化类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OccurrenceRevisionAspect {
    /// 未知或跨域修改，必须使所有派生结果失效。
    All,
    /// 共享定义、occurrence 链接或路径结构。
    Structure,
    /// 局部或路径位姿。
    Transform,
    /// 抑制、固定、参考件等求解参与状态。
    Participation,
    /// 显隐和外观。
    Display,
    /// 活动配置、配置继承或配置内容。
    Configuration,
    /// 用户属性和非几何元数据。
    Properties,
}

/// 一个 revision 相对主父的确定性变化集合。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OccurrenceRevisionChangeSet {
    aspects: BTreeSet<OccurrenceRevisionAspect>,
}

impl OccurrenceRevisionChangeSet {
    /// 创建空变化集合，可用于纯标签或检查点 revision。
    pub fn new() -> Self {
        Self::default()
    }

    /// 创建使所有派生值失效的保守集合。
    pub fn all() -> Self {
        Self { aspects: BTreeSet::from([OccurrenceRevisionAspect::All]) }
    }

    /// 添加变化类别。
    pub fn insert(&mut self, aspect: OccurrenceRevisionAspect) {
        self.aspects.insert(aspect);
    }

    /// 添加一组变化类别。
    pub fn extend(&mut self, aspects: impl IntoIterator<Item = OccurrenceRevisionAspect>) {
        self.aspects.extend(aspects);
    }

    /// 是否没有领域数据变化。
    pub fn is_empty(&self) -> bool {
        self.aspects.is_empty()
    }

    /// 按稳定顺序遍历变化类别。
    pub fn iter(&self) -> impl Iterator<Item = OccurrenceRevisionAspect> + '_ {
        self.aspects.iter().copied()
    }
}

/// 版本化 occurrence 文档错误。
#[derive(Debug, Clone)]
pub enum VersionedOccurrenceError {
    /// 通用 revision 操作错误。
    Revision(RevisionError),
    /// occurrence 结构未通过提交验证。
    InvalidStructure(OccurrenceValidationReport),
    /// 实例状态未通过提交验证。
    InvalidState(OccurrenceStateValidationReport),
}

impl From<RevisionError> for VersionedOccurrenceError {
    fn from(value: RevisionError) -> Self {
        Self::Revision(value)
    }
}

/// 成功提交 occurrence revision 后的报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceRevisionCommitReport {
    /// 提交分支。
    pub branch_id: RevisionBranchId,
    /// 基础 revision。
    pub base_revision: RevisionId,
    /// 新 revision。
    pub revision_id: RevisionId,
    /// 提交后的仓库规模。
    pub statistics: RevisionStatistics,
    /// 领域变化类别数量。
    pub change_count: usize,
}
