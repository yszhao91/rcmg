use alloc::collections::BTreeSet;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::{
    Revision, RevisionBranch, RevisionBranchId, RevisionDag, RevisionError, RevisionId,
    RevisionStatistics,
};

impl<T> RevisionDag<T> {
    /// 返回根 revision。
    pub fn root(&self) -> RevisionId {
        self.root
    }

    /// 查询 revision。
    pub fn revision(&self, id: RevisionId) -> Option<&Revision<T>> {
        self.revisions.get(&id)
    }

    /// 查询共享快照句柄。
    pub fn snapshot(&self, id: RevisionId) -> Result<Arc<T>, RevisionError> {
        self.revisions
            .get(&id)
            .map(Revision::snapshot_arc)
            .ok_or(RevisionError::MissingRevision(id))
    }

    /// 查询分支。
    pub fn branch(&self, id: RevisionBranchId) -> Option<&RevisionBranch> {
        self.branches.get(&id)
    }

    /// 按稳定 ID 遍历分支。
    pub fn branches(&self) -> impl Iterator<Item = &RevisionBranch> {
        self.branches.values()
    }

    /// 查询分支头 revision。
    pub fn branch_head(&self, id: RevisionBranchId) -> Result<RevisionId, RevisionError> {
        self.branches
            .get(&id)
            .map(|branch| branch.head)
            .ok_or(RevisionError::MissingBranch(id))
    }

    /// 按稳定 ID 遍历直接子 revision。
    pub fn children(
        &self,
        id: RevisionId,
    ) -> Result<impl Iterator<Item = RevisionId> + '_, RevisionError> {
        if !self.revisions.contains_key(&id) {
            return Err(RevisionError::MissingRevision(id));
        }
        Ok(self.children.get(&id).into_iter().flatten().copied())
    }

    /// 返回主父，可直接作为线性撤销目标。
    pub fn undo_target(&self, id: RevisionId) -> Result<Option<RevisionId>, RevisionError> {
        let revision = self
            .revisions
            .get(&id)
            .ok_or(RevisionError::MissingRevision(id))?;
        Ok(revision.parents.first().copied())
    }

    /// 返回全部直接子项，调用方必须在分叉时显式选择重做目标。
    pub fn redo_candidates(&self, id: RevisionId) -> Result<Vec<RevisionId>, RevisionError> {
        Ok(self.children(id)?.collect())
    }

    /// 判断 `ancestor` 是否为 `descendant` 的祖先，节点自身视为自身祖先。
    pub fn is_ancestor(
        &self,
        ancestor: RevisionId,
        descendant: RevisionId,
    ) -> Result<bool, RevisionError> {
        if !self.revisions.contains_key(&ancestor) {
            return Err(RevisionError::MissingRevision(ancestor));
        }
        if !self.revisions.contains_key(&descendant) {
            return Err(RevisionError::MissingRevision(descendant));
        }
        let mut pending = Vec::from([descendant]);
        let mut visited = BTreeSet::new();
        while let Some(current) = pending.pop() {
            if current == ancestor {
                return Ok(true);
            }
            if visited.insert(current) {
                pending.extend(self.revisions[&current].parents.iter().copied());
            }
        }
        Ok(false)
    }

    /// 返回规模统计。
    pub fn statistics(&self) -> RevisionStatistics {
        RevisionStatistics {
            revision_count: self.revisions.len(),
            branch_count: self.branches.len(),
            merge_revision_count: self
                .revisions
                .values()
                .filter(|revision| revision.parents.len() > 1)
                .count(),
        }
    }
}
