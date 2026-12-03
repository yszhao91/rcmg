use alloc::string::String;
use alloc::sync::Arc;
use rcmg_core::{
    RevisionBranch, RevisionBranchId, RevisionDag, RevisionError, RevisionId,
    RevisionMetadata, RevisionStatistics,
};

use super::super::AssemblyOccurrenceDag;
use super::super::state::OccurrenceStateStore;
use super::{
    OccurrenceRevisionAspect, OccurrenceRevisionChangeSet, OccurrenceRevisionCommitReport,
    VersionedOccurrenceError, VersionedOccurrenceSnapshot,
};

/// occurrence 结构和实例状态共用的版本化文档。
#[derive(Debug, Clone)]
pub struct VersionedOccurrenceDocument {
    history: RevisionDag<VersionedOccurrenceSnapshot>,
}

impl VersionedOccurrenceDocument {
    /// 以一份通过验证的根快照创建文档。
    pub fn new(
        root_revision: RevisionId,
        structure: AssemblyOccurrenceDag,
        state: OccurrenceStateStore,
        metadata: RevisionMetadata,
        branch_id: RevisionBranchId,
        branch_name: impl Into<String>,
    ) -> Result<Self, VersionedOccurrenceError> {
        validate_snapshot(&structure, &state)?;
        let snapshot = VersionedOccurrenceSnapshot::new(
            structure,
            state,
            OccurrenceRevisionChangeSet::all(),
        );
        Ok(Self {
            history: RevisionDag::new(
                root_revision,
                snapshot,
                metadata,
                branch_id,
                branch_name,
            ),
        })
    }

    /// 查询 revision 快照，共享底层不可变数据。
    pub fn snapshot(
        &self,
        revision_id: RevisionId,
    ) -> Result<Arc<VersionedOccurrenceSnapshot>, VersionedOccurrenceError> {
        Ok(self.history.snapshot(revision_id)?)
    }

    /// 查询分支头。
    pub fn branch_head(
        &self,
        branch_id: RevisionBranchId,
    ) -> Result<RevisionId, VersionedOccurrenceError> {
        Ok(self.history.branch_head(branch_id)?)
    }

    /// 查询 revision 的主父；根 revision 返回 `None`。
    pub fn primary_parent(
        &self,
        revision_id: RevisionId,
    ) -> Result<Option<RevisionId>, VersionedOccurrenceError> {
        let revision = self.history.revision(revision_id)
            .ok_or(RevisionError::MissingRevision(revision_id))?;
        Ok(revision.parents.first().copied())
    }

    /// 按稳定 ID 遍历分支。
    pub fn branches(&self) -> impl Iterator<Item = &RevisionBranch> {
        self.history.branches()
    }

    /// 从已有 revision 创建配置或方案分支。
    pub fn create_branch(
        &mut self,
        branch_id: RevisionBranchId,
        name: impl Into<String>,
        from: RevisionId,
    ) -> Result<(), VersionedOccurrenceError> {
        Ok(self.history.create_branch(branch_id, name, from)?)
    }

    /// 移动分支头，用于撤销、重做和显式检出。
    pub fn move_branch_head(
        &mut self,
        branch_id: RevisionBranchId,
        revision_id: RevisionId,
    ) -> Result<RevisionId, VersionedOccurrenceError> {
        Ok(self.history.move_branch_head(branch_id, revision_id)?)
    }

    /// 从分支头创建隔离领域编辑副本。
    pub fn begin_edit(
        &self,
        branch_id: RevisionBranchId,
    ) -> Result<OccurrenceDocumentEdit, VersionedOccurrenceError> {
        let base_revision = self.history.branch_head(branch_id)?;
        let snapshot = self.history.snapshot(base_revision)?;
        Ok(OccurrenceDocumentEdit {
            branch_id,
            base_revision,
            structure: snapshot.structure().clone(),
            state: snapshot.state().clone(),
            changes: OccurrenceRevisionChangeSet::new(),
        })
    }

    /// 返回版本仓库规模。
    pub fn statistics(&self) -> RevisionStatistics {
        self.history.statistics()
    }
}

/// 一次同时编辑 occurrence 结构与状态的隔离工作副本。
pub struct OccurrenceDocumentEdit {
    branch_id: RevisionBranchId,
    base_revision: RevisionId,
    structure: AssemblyOccurrenceDag,
    state: OccurrenceStateStore,
    changes: OccurrenceRevisionChangeSet,
}

impl OccurrenceDocumentEdit {
    /// 编辑开始时的 revision。
    pub fn base_revision(&self) -> RevisionId {
        self.base_revision
    }

    /// 修改 occurrence 结构工作副本。
    pub fn structure_mut(&mut self) -> &mut AssemblyOccurrenceDag {
        self.changes.insert(OccurrenceRevisionAspect::Structure);
        &mut self.structure
    }

    /// 修改实例状态工作副本。
    pub fn state_mut(&mut self) -> &mut OccurrenceStateStore {
        self.changes.extend([
            OccurrenceRevisionAspect::Transform,
            OccurrenceRevisionAspect::Participation,
            OccurrenceRevisionAspect::Display,
            OccurrenceRevisionAspect::Configuration,
            OccurrenceRevisionAspect::Properties,
        ]);
        &mut self.state
    }

    /// 由类型化命令补充更精确的领域变化类别。
    pub fn mark_change(&mut self, aspect: OccurrenceRevisionAspect) {
        self.changes.insert(aspect);
    }

    /// 查询当前工作副本已记录的变化集合。
    pub fn changes(&self) -> &OccurrenceRevisionChangeSet {
        &self.changes
    }

    /// 完整验证并原子创建 revision。
    pub fn commit(
        self,
        document: &mut VersionedOccurrenceDocument,
        revision_id: RevisionId,
        metadata: RevisionMetadata,
    ) -> Result<OccurrenceRevisionCommitReport, VersionedOccurrenceError> {
        let actual = document.history.branch_head(self.branch_id)?;
        if actual != self.base_revision {
            return Err(RevisionError::BranchHeadMoved {
                branch_id: self.branch_id,
                expected: self.base_revision,
                actual,
            }.into());
        }
        validate_snapshot(&self.structure, &self.state)?;
        let change_count = self.changes.iter().count();
        let snapshot = VersionedOccurrenceSnapshot::new(
            self.structure,
            self.state,
            self.changes,
        );
        document.history.commit(self.branch_id, revision_id, snapshot, metadata)?;
        Ok(OccurrenceRevisionCommitReport {
            branch_id: self.branch_id,
            base_revision: self.base_revision,
            revision_id,
            statistics: document.history.statistics(),
            change_count,
        })
    }
}

fn validate_snapshot(
    structure: &AssemblyOccurrenceDag,
    state: &OccurrenceStateStore,
) -> Result<(), VersionedOccurrenceError> {
    let structure_report = structure.validate();
    if !structure_report.is_valid() {
        return Err(VersionedOccurrenceError::InvalidStructure(structure_report));
    }
    let state_report = state.validate(structure);
    if !state_report.is_valid() {
        return Err(VersionedOccurrenceError::InvalidState(state_report));
    }
    Ok(())
}
