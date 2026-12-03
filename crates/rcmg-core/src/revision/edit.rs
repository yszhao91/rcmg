use super::{RevisionBranchId, RevisionDag, RevisionError, RevisionId, RevisionMetadata};

/// 从特定分支头开始的隔离编辑副本。
#[derive(Debug, Clone)]
pub struct RevisionEdit<T> {
    branch_id: RevisionBranchId,
    base_revision: RevisionId,
    working: T,
}

impl<T: Clone> RevisionDag<T> {
    /// 克隆分支头快照，开始乐观隔离编辑。
    pub fn begin_edit(
        &self,
        branch_id: RevisionBranchId,
    ) -> Result<RevisionEdit<T>, RevisionError> {
        let base_revision = RevisionDag::<T>::branch_head(self, branch_id)?;
        let working = self.revisions[&base_revision].snapshot().clone();
        Ok(RevisionEdit {
            branch_id,
            base_revision,
            working,
        })
    }
}

impl<T> RevisionEdit<T> {
    /// 编辑开始时的 revision。
    pub fn base_revision(&self) -> RevisionId {
        self.base_revision
    }

    /// 借用工作副本。
    pub fn value(&self) -> &T {
        &self.working
    }

    /// 修改工作副本。
    pub fn value_mut(&mut self) -> &mut T {
        &mut self.working
    }

    /// 在分支头未变化时提交工作副本。
    pub fn commit(
        self,
        history: &mut RevisionDag<T>,
        revision_id: RevisionId,
        metadata: RevisionMetadata,
    ) -> Result<(), RevisionError> {
        let actual = RevisionDag::<T>::branch_head(history, self.branch_id)?;
        if actual != self.base_revision {
            return Err(RevisionError::BranchHeadMoved {
                branch_id: self.branch_id,
                expected: self.base_revision,
                actual,
            });
        }
        history.commit(self.branch_id, revision_id, self.working, metadata)?;
        Ok(())
    }
}
