use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::{
    Revision, RevisionBranch, RevisionBranchId, RevisionError, RevisionId, RevisionMetadata,
};

/// 以 `Arc` 共享不可变快照的 revision DAG。
#[derive(Debug, Clone)]
pub struct RevisionDag<T> {
    pub(super) root: RevisionId,
    pub(super) revisions: BTreeMap<RevisionId, Revision<T>>,
    pub(super) children: BTreeMap<RevisionId, BTreeSet<RevisionId>>,
    pub(super) branches: BTreeMap<RevisionBranchId, RevisionBranch>,
    pub(super) next_sequence: u64,
}

impl<T> RevisionDag<T> {
    /// 创建包含根快照和首个分支的仓库。
    pub fn new(
        root_id: RevisionId,
        root_snapshot: T,
        root_metadata: RevisionMetadata,
        branch_id: RevisionBranchId,
        branch_name: impl Into<String>,
    ) -> Self {
        let revision = Revision {
            id: root_id,
            parents: Vec::new(),
            logical_sequence: 0,
            metadata: root_metadata,
            snapshot: Arc::new(root_snapshot),
        };
        let mut revisions = BTreeMap::new();
        revisions.insert(root_id, revision);
        let mut children = BTreeMap::new();
        children.insert(root_id, BTreeSet::new());
        let mut branches = BTreeMap::new();
        branches.insert(
            branch_id,
            RevisionBranch {
                id: branch_id,
                name: branch_name.into(),
                head: root_id,
            },
        );
        Self {
            root: root_id,
            revisions,
            children,
            branches,
            next_sequence: 1,
        }
    }

    /// 从已有 revision 创建新分支。
    pub fn create_branch(
        &mut self,
        branch_id: RevisionBranchId,
        name: impl Into<String>,
        from: RevisionId,
    ) -> Result<(), RevisionError> {
        if self.branches.contains_key(&branch_id) {
            return Err(RevisionError::DuplicateBranch(branch_id));
        }
        if !self.revisions.contains_key(&from) {
            return Err(RevisionError::MissingRevision(from));
        }
        self.branches.insert(
            branch_id,
            RevisionBranch {
                id: branch_id,
                name: name.into(),
                head: from,
            },
        );
        Ok(())
    }

    /// 删除非最后一个分支；revision 内容保持不变。
    pub fn remove_branch(
        &mut self,
        branch_id: RevisionBranchId,
    ) -> Result<RevisionBranch, RevisionError> {
        if !self.branches.contains_key(&branch_id) {
            return Err(RevisionError::MissingBranch(branch_id));
        }
        if self.branches.len() == 1 {
            return Err(RevisionError::LastBranch);
        }
        Ok(self.branches.remove(&branch_id).expect("分支存在性已检查"))
    }

    /// 移动分支头，可用于撤销、重做或显式检出。
    pub fn move_branch_head(
        &mut self,
        branch_id: RevisionBranchId,
        revision_id: RevisionId,
    ) -> Result<RevisionId, RevisionError> {
        if !self.revisions.contains_key(&revision_id) {
            return Err(RevisionError::MissingRevision(revision_id));
        }
        let branch = self
            .branches
            .get_mut(&branch_id)
            .ok_or(RevisionError::MissingBranch(branch_id))?;
        let previous = branch.head;
        branch.head = revision_id;
        Ok(previous)
    }

    /// 在分支头之后创建普通提交。
    pub fn commit(
        &mut self,
        branch_id: RevisionBranchId,
        revision_id: RevisionId,
        snapshot: T,
        metadata: RevisionMetadata,
    ) -> Result<&Revision<T>, RevisionError> {
        self.commit_merge(branch_id, revision_id, snapshot, metadata, Vec::new())
    }

    /// 创建具有主父和零个或多个合并父的提交。
    pub fn commit_merge(
        &mut self,
        branch_id: RevisionBranchId,
        revision_id: RevisionId,
        snapshot: T,
        metadata: RevisionMetadata,
        secondary_parents: Vec<RevisionId>,
    ) -> Result<&Revision<T>, RevisionError> {
        if self.revisions.contains_key(&revision_id) {
            return Err(RevisionError::DuplicateRevision(revision_id));
        }
        let primary = self
            .branches
            .get(&branch_id)
            .ok_or(RevisionError::MissingBranch(branch_id))?
            .head;
        let mut unique = BTreeSet::new();
        unique.insert(primary);
        for parent in &secondary_parents {
            if !self.revisions.contains_key(parent) {
                return Err(RevisionError::MissingRevision(*parent));
            }
            if !unique.insert(*parent) {
                return Err(RevisionError::DuplicateParent {
                    revision_id,
                    parent_id: *parent,
                });
            }
        }
        let sequence = self.next_sequence;
        self.next_sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(RevisionError::SequenceExhausted)?;
        let mut parents = Vec::with_capacity(1 + secondary_parents.len());
        parents.push(primary);
        parents.extend(secondary_parents);
        self.revisions.insert(
            revision_id,
            Revision {
                id: revision_id,
                parents: parents.clone(),
                logical_sequence: sequence,
                metadata,
                snapshot: Arc::new(snapshot),
            },
        );
        self.children.entry(revision_id).or_default();
        for parent in parents {
            self.children.entry(parent).or_default().insert(revision_id);
        }
        self.branches
            .get_mut(&branch_id)
            .expect("分支存在性已检查")
            .head = revision_id;
        Ok(self.revisions.get(&revision_id).expect("revision 已插入"))
    }
}
