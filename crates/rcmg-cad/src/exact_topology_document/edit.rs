use alloc::sync::Arc;
use rcmg_core::{RevisionBranchId, RevisionError, RevisionId, RevisionMetadata};
use rcmg_topo::BRepTopology;

use super::{
    ExactTopologyCommitReport, ExactTopologyDocument, ExactTopologyDocumentError,
    ExactTopologySnapshot,
};
use crate::{ExactTopologyMigration, ExactTopologyNameTable};

/// 一次隔离的精确拓扑编辑。
pub struct ExactTopologyDocumentEdit {
    branch_id: RevisionBranchId,
    base_revision: RevisionId,
    topology: BRepTopology,
    source: Arc<ExactTopologySnapshot>,
}

impl ExactTopologyDocumentEdit {
    pub(super) fn new(
        branch_id: RevisionBranchId,
        base_revision: RevisionId,
        topology: BRepTopology,
        source: Arc<ExactTopologySnapshot>,
    ) -> Self {
        Self {
            branch_id,
            base_revision,
            topology,
            source,
        }
    }

    /// 编辑开始时的 revision。
    pub fn base_revision(&self) -> RevisionId {
        self.base_revision
    }

    /// 借用来源名称表，用于构造目标名称表和迁移。
    pub fn source_names(&self) -> &ExactTopologyNameTable {
        self.source.names()
    }

    /// 修改隔离 B-Rep 工作副本。
    pub fn topology_mut(&mut self) -> &mut BRepTopology {
        &mut self.topology
    }

    /// 验证拓扑、名称和迁移后原子创建 revision。
    pub fn commit(
        self,
        document: &mut ExactTopologyDocument,
        revision_id: RevisionId,
        names: ExactTopologyNameTable,
        migration: ExactTopologyMigration,
        metadata: RevisionMetadata,
    ) -> Result<ExactTopologyCommitReport, ExactTopologyDocumentError> {
        let actual = document.history.branch_head(self.branch_id)?;
        if actual != self.base_revision {
            return Err(RevisionError::BranchHeadMoved {
                branch_id: self.branch_id,
                expected: self.base_revision,
                actual,
            }
            .into());
        }
        super::document::validate_topology(&self.topology, document.validation_options)?;
        if names.revision_id() != revision_id {
            return Err(ExactTopologyDocumentError::NameRevisionMismatch {
                expected: revision_id,
                actual: names.revision_id(),
            });
        }
        let migration_report = migration.validate(self.source.names(), &names);
        if !migration_report.is_valid() {
            return Err(ExactTopologyDocumentError::InvalidMigration(
                migration_report,
            ));
        }
        let snapshot = ExactTopologySnapshot::child(self.topology, names, migration);
        document
            .history
            .commit(self.branch_id, revision_id, snapshot, metadata)?;
        Ok(ExactTopologyCommitReport {
            branch_id: self.branch_id,
            base_revision: self.base_revision,
            revision_id,
            statistics: document.history.statistics(),
        })
    }
}
