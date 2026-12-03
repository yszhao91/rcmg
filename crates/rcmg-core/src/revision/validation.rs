use crate::directed_graph::topological_order;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use super::{RevisionBranchId, RevisionDag, RevisionId};

/// revision DAG 完整性问题。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevisionValidationIssueKind {
    /// 根 revision 缺失。
    MissingRoot(RevisionId),
    /// 根 revision 错误地拥有父项。
    RootHasParents(RevisionId),
    /// 父 revision 缺失。
    MissingParent {
        /// 子 revision。
        revision_id: RevisionId,
        /// 缺失父项。
        parent_id: RevisionId,
    },
    /// revision 重复列出同一父项。
    DuplicateParent {
        /// 子 revision。
        revision_id: RevisionId,
        /// 重复父项。
        parent_id: RevisionId,
    },
    /// 父项的反向 children 索引缺失。
    MissingChildIndex {
        /// 父 revision。
        parent_id: RevisionId,
        /// 子 revision。
        child_id: RevisionId,
    },
    /// children 索引指向不存在或不互惠的关系。
    InvalidChildIndex {
        /// 父 revision。
        parent_id: RevisionId,
        /// 子 revision。
        child_id: RevisionId,
    },
    /// 分支头 revision 缺失。
    MissingBranchHead {
        /// 分支身份。
        branch_id: RevisionBranchId,
        /// 缺失 revision。
        revision_id: RevisionId,
    },
    /// 两个 revision 共享逻辑序号。
    DuplicateLogicalSequence(u64),
    /// next sequence 没有领先于已有 revision。
    InvalidNextSequence(u64),
    /// revision 父子关系形成环。
    Cycle,
}

/// 一条 revision 完整性诊断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevisionValidationIssue {
    /// 问题类型和稳定身份。
    pub kind: RevisionValidationIssueKind,
}

/// revision DAG 完整性报告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevisionValidationReport {
    /// 全部问题。
    pub issues: Vec<RevisionValidationIssue>,
}

impl RevisionValidationReport {
    /// 没有发现问题时返回真。
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

impl<T> RevisionDag<T> {
    /// 验证父子互惠、分支头、序号和无环性。
    pub fn validate(&self) -> RevisionValidationReport {
        let mut issues = Vec::new();
        match self.revisions.get(&self.root) {
            None => push(
                &mut issues,
                RevisionValidationIssueKind::MissingRoot(self.root),
            ),
            Some(root) if !root.parents.is_empty() => {
                push(
                    &mut issues,
                    RevisionValidationIssueKind::RootHasParents(self.root),
                );
            }
            Some(_) => {}
        }
        let mut sequences = BTreeSet::new();
        // 复用本轮父引用检查形成无环充分证明，不额外遍历正常提交历史。
        let mut ordered_parents = true;
        for (id, revision) in &self.revisions {
            if !sequences.insert(revision.logical_sequence) {
                push(
                    &mut issues,
                    RevisionValidationIssueKind::DuplicateLogicalSequence(
                        revision.logical_sequence,
                    ),
                );
            }
            let mut parents = BTreeSet::new();
            for parent in &revision.parents {
                if !parents.insert(*parent) {
                    push(
                        &mut issues,
                        RevisionValidationIssueKind::DuplicateParent {
                            revision_id: *id,
                            parent_id: *parent,
                        },
                    );
                }
                match self.revisions.get(parent) {
                    None => push(
                        &mut issues,
                        RevisionValidationIssueKind::MissingParent {
                            revision_id: *id,
                            parent_id: *parent,
                        },
                    ),
                    Some(parent_revision) => {
                        ordered_parents &=
                            parent_revision.logical_sequence < revision.logical_sequence;
                        if !self
                            .children
                            .get(parent)
                            .is_some_and(|set| set.contains(id))
                        {
                            push(
                                &mut issues,
                                RevisionValidationIssueKind::MissingChildIndex {
                                    parent_id: *parent,
                                    child_id: *id,
                                },
                            );
                        }
                    }
                }
            }
        }
        validate_children(self, &mut issues);
        for branch in self.branches.values() {
            if !self.revisions.contains_key(&branch.head) {
                push(
                    &mut issues,
                    RevisionValidationIssueKind::MissingBranchHead {
                        branch_id: branch.id,
                        revision_id: branch.head,
                    },
                );
            }
        }
        if self
            .revisions
            .values()
            .any(|revision| revision.logical_sequence >= self.next_sequence)
        {
            push(
                &mut issues,
                RevisionValidationIssueKind::InvalidNextSequence(self.next_sequence),
            );
        }
        if !ordered_parents {
            let known_parents = !issues.iter().any(|issue| {
                matches!(
                    issue.kind,
                    RevisionValidationIssueKind::MissingParent { .. }
                )
            });
            if has_cycle(self, known_parents) {
                push(&mut issues, RevisionValidationIssueKind::Cycle);
            }
        }
        RevisionValidationReport { issues }
    }
}

fn validate_children<T>(dag: &RevisionDag<T>, issues: &mut Vec<RevisionValidationIssue>) {
    for (parent_id, children) in &dag.children {
        for child_id in children {
            let valid = dag
                .revisions
                .get(child_id)
                .is_some_and(|child| child.parents.contains(parent_id));
            if !dag.revisions.contains_key(parent_id) || !valid {
                push(
                    issues,
                    RevisionValidationIssueKind::InvalidChildIndex {
                        parent_id: *parent_id,
                        child_id: *child_id,
                    },
                );
            }
        }
    }
}

fn has_cycle<T>(dag: &RevisionDag<T>, known_parents: bool) -> bool {
    // 反转全部边不改变循环真值；直接借用作者parents，不复制邻接或信任children。
    let result = topological_order(
        dag.revisions.keys().copied(),
        |id| {
            dag.revisions[id]
                .parents
                .iter()
                .copied()
                .filter(|parent| known_parents || dag.revisions.contains_key(parent))
        },
        Vec::new(),
    )
    .unwrap_or_else(|_| unreachable!("修订键唯一且适配器过滤了未登记父项"));
    !result.complete
}

fn push(issues: &mut Vec<RevisionValidationIssue>, kind: RevisionValidationIssueKind) {
    issues.push(RevisionValidationIssue { kind });
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod profiles;
