use alloc::vec::Vec;
use rcmg_core::{RevisionError, RevisionId};

use super::{ExactTopologyDocument, ExactTopologyDocumentError};
use crate::{ExactMigrationResolution, ExactPersistentSubshapeId, ExactTopologyMigration};

impl ExactTopologyDocument {
    /// 沿主父链组合来源到目标 revision 的完整拓扑迁移。
    pub fn migration_between(
        &self,
        source: RevisionId,
        target: RevisionId,
    ) -> Result<ExactTopologyMigration, ExactTopologyDocumentError> {
        if source == target {
            return Err(ExactTopologyDocumentError::NotPrimaryAncestor { source, target });
        }
        let child_chain = self.primary_child_chain(source, target)?;
        let first_child = child_chain[0];
        let first_snapshot = self.history.snapshot(first_child)?;
        let mut composed = first_snapshot
            .migration_from_primary_parent()
            .cloned()
            .ok_or(ExactTopologyDocumentError::MissingMigration(first_child))?;
        let source_snapshot = self.history.snapshot(source)?;
        let mut previous_snapshot = first_snapshot;
        for child_revision in child_chain.into_iter().skip(1) {
            let child_snapshot = self.history.snapshot(child_revision)?;
            let migration = child_snapshot
                .migration_from_primary_parent()
                .ok_or(ExactTopologyDocumentError::MissingMigration(child_revision))?;
            composed = ExactTopologyMigration::compose(
                &composed,
                migration,
                source_snapshot.names(),
                previous_snapshot.names(),
                child_snapshot.names(),
            )?;
            previous_snapshot = child_snapshot;
        }
        Ok(composed)
    }

    /// 迁移一个持久身份；同 revision 查询直接返回原身份。
    pub fn migrate_identity(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        id: &ExactPersistentSubshapeId,
    ) -> Result<ExactMigrationResolution, ExactTopologyDocumentError> {
        if source_revision == target_revision {
            return Ok(ExactMigrationResolution::Unique(id.clone()));
        }
        Ok(self
            .migration_between(source_revision, target_revision)?
            .migrate(id))
    }

    fn primary_child_chain(
        &self,
        source: RevisionId,
        target: RevisionId,
    ) -> Result<Vec<RevisionId>, ExactTopologyDocumentError> {
        if self.history.revision(source).is_none() {
            return Err(RevisionError::MissingRevision(source).into());
        }
        let mut reverse = Vec::new();
        let mut cursor = target;
        while cursor != source {
            let revision = self
                .history
                .revision(cursor)
                .ok_or(RevisionError::MissingRevision(cursor))?;
            reverse.push(cursor);
            let Some(parent) = revision.parents.first().copied() else {
                return Err(ExactTopologyDocumentError::NotPrimaryAncestor { source, target });
            };
            cursor = parent;
        }
        reverse.reverse();
        Ok(reverse)
    }
}
