use alloc::string::String;
use alloc::sync::Arc;
use rcmg_core::{
    RevisionBranch, RevisionBranchId, RevisionDag, RevisionId, RevisionMetadata, RevisionStatistics,
};
use rcmg_topo::{BRepTopology, ExactBRepValidationOptions, validate_exact_brep};

use super::{ExactTopologyDocumentEdit, ExactTopologyDocumentError, ExactTopologySnapshot};
use crate::ExactTopologyNameTable;

/// 共享不可变快照的精确拓扑版本化文档。
#[derive(Debug, Clone)]
pub struct ExactTopologyDocument {
    pub(super) history: RevisionDag<ExactTopologySnapshot>,
    pub(super) validation_options: ExactBRepValidationOptions,
}

impl ExactTopologyDocument {
    /// 从经过验证的根拓扑和同 revision 名称表创建文档。
    pub fn new(
        root_revision: RevisionId,
        topology: BRepTopology,
        names: ExactTopologyNameTable,
        metadata: RevisionMetadata,
        branch_id: RevisionBranchId,
        branch_name: impl Into<String>,
        validation_options: ExactBRepValidationOptions,
    ) -> Result<Self, ExactTopologyDocumentError> {
        validate_topology(&topology, validation_options)?;
        if names.revision_id() != root_revision {
            return Err(ExactTopologyDocumentError::NameRevisionMismatch {
                expected: root_revision,
                actual: names.revision_id(),
            });
        }
        Ok(Self {
            history: RevisionDag::new(
                root_revision,
                ExactTopologySnapshot::root(topology, names),
                metadata,
                branch_id,
                branch_name,
            ),
            validation_options,
        })
    }

    /// 查询共享快照句柄。
    pub fn snapshot(
        &self,
        revision_id: RevisionId,
    ) -> Result<Arc<ExactTopologySnapshot>, ExactTopologyDocumentError> {
        Ok(self.history.snapshot(revision_id)?)
    }

    /// 查询分支头。
    pub fn branch_head(
        &self,
        branch_id: RevisionBranchId,
    ) -> Result<RevisionId, ExactTopologyDocumentError> {
        Ok(self.history.branch_head(branch_id)?)
    }

    /// 按稳定 ID 遍历分支。
    pub fn branches(&self) -> impl Iterator<Item = &RevisionBranch> {
        self.history.branches()
    }

    /// 从已有 revision 创建方案分支。
    pub fn create_branch(
        &mut self,
        branch_id: RevisionBranchId,
        name: impl Into<String>,
        from: RevisionId,
    ) -> Result<(), ExactTopologyDocumentError> {
        Ok(self.history.create_branch(branch_id, name, from)?)
    }

    /// 移动分支头，用于撤销、重做和显式检出。
    pub fn move_branch_head(
        &mut self,
        branch_id: RevisionBranchId,
        revision_id: RevisionId,
    ) -> Result<RevisionId, ExactTopologyDocumentError> {
        Ok(self.history.move_branch_head(branch_id, revision_id)?)
    }

    /// 从分支头创建隔离编辑副本。
    pub fn begin_edit(
        &self,
        branch_id: RevisionBranchId,
    ) -> Result<ExactTopologyDocumentEdit, ExactTopologyDocumentError> {
        let base_revision = self.history.branch_head(branch_id)?;
        let snapshot = self.history.snapshot(base_revision)?;
        Ok(ExactTopologyDocumentEdit::new(
            branch_id,
            base_revision,
            snapshot.topology().clone(),
            Arc::clone(&snapshot),
        ))
    }

    /// 返回版本仓库规模。
    pub fn statistics(&self) -> RevisionStatistics {
        self.history.statistics()
    }
}

pub(super) fn validate_topology(
    topology: &BRepTopology,
    options: ExactBRepValidationOptions,
) -> Result<(), ExactTopologyDocumentError> {
    let report = validate_exact_brep(topology, options);
    if !report.is_valid() {
        return Err(ExactTopologyDocumentError::InvalidTopology(report));
    }
    Ok(())
}
