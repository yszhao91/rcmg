use alloc::sync::Arc;
use rcmg_core::{RevisionBranchId, RevisionError, RevisionId, RevisionStatistics};
use rcmg_topo::{BRepTopology, ExactBRepValidationReport};

use crate::{
    ExactMigrationCompositionError, ExactTopologyMigration, ExactTopologyMigrationValidationReport,
    ExactTopologyNameTable,
};

/// 一个 revision 中不可分割的精确拓扑、名称表和主父迁移。
#[derive(Debug, Clone)]
pub struct ExactTopologySnapshot {
    topology: Arc<BRepTopology>,
    names: Arc<ExactTopologyNameTable>,
    migration_from_primary_parent: Option<Arc<ExactTopologyMigration>>,
}

impl ExactTopologySnapshot {
    pub(super) fn root(topology: BRepTopology, names: ExactTopologyNameTable) -> Self {
        Self {
            topology: Arc::new(topology),
            names: Arc::new(names),
            migration_from_primary_parent: None,
        }
    }

    pub(super) fn child(
        topology: BRepTopology,
        names: ExactTopologyNameTable,
        migration: ExactTopologyMigration,
    ) -> Self {
        Self {
            topology: Arc::new(topology),
            names: Arc::new(names),
            migration_from_primary_parent: Some(Arc::new(migration)),
        }
    }

    /// 借用权威精确拓扑。
    pub fn topology(&self) -> &BRepTopology {
        self.topology.as_ref()
    }

    /// 借用当前 revision 的持久名称表。
    pub fn names(&self) -> &ExactTopologyNameTable {
        self.names.as_ref()
    }

    /// 返回从主父到当前 revision 的迁移图；根 revision 返回 `None`。
    pub fn migration_from_primary_parent(&self) -> Option<&ExactTopologyMigration> {
        self.migration_from_primary_parent.as_deref()
    }
}

/// 版本化精确拓扑文档错误。
#[derive(Debug, Clone)]
pub enum ExactTopologyDocumentError {
    /// 通用 revision 操作失败。
    Revision(RevisionError),
    /// B-Rep 没有通过专业验证。
    InvalidTopology(ExactBRepValidationReport),
    /// 名称表绑定的 revision 与目标 revision 不一致。
    NameRevisionMismatch {
        /// 预期 revision。
        expected: RevisionId,
        /// 名称表实际 revision。
        actual: RevisionId,
    },
    /// 主父迁移没有通过完整性验证。
    InvalidMigration(ExactTopologyMigrationValidationReport),
    /// 多阶段迁移组合失败，保留原始 revision 边界或验证诊断。
    Composition(ExactMigrationCompositionError),
    /// 子 revision 缺失必需主父迁移。
    MissingMigration(RevisionId),
    /// 来源不是目标的主父链祖先。
    NotPrimaryAncestor {
        /// 请求来源。
        source: RevisionId,
        /// 请求目标。
        target: RevisionId,
    },
}

impl From<RevisionError> for ExactTopologyDocumentError {
    fn from(value: RevisionError) -> Self {
        Self::Revision(value)
    }
}

impl From<ExactMigrationCompositionError> for ExactTopologyDocumentError {
    fn from(value: ExactMigrationCompositionError) -> Self {
        Self::Composition(value)
    }
}

/// 成功提交精确拓扑 revision 后的报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactTopologyCommitReport {
    /// 提交分支。
    pub branch_id: RevisionBranchId,
    /// 基础 revision。
    pub base_revision: RevisionId,
    /// 新 revision。
    pub revision_id: RevisionId,
    /// 提交后的版本仓库规模。
    pub statistics: RevisionStatistics,
}
