use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

/// 稳定 revision 身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RevisionId(pub u64);

impl RevisionId {
    /// 创建 revision 身份。
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// 返回底层数值。
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// 稳定分支身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RevisionBranchId(pub u64);

impl RevisionBranchId {
    /// 创建分支身份。
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// 返回底层数值。
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// 不参与版本排序的提交元数据。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RevisionMetadata {
    /// 用户可见提交说明。
    pub label: String,
    /// 可选确定性命令摘要，用于回放审计。
    pub command_digest: Option<String>,
}

/// 一个不可变 revision 记录。
#[derive(Debug, Clone)]
pub struct Revision<T> {
    /// revision 稳定身份。
    pub id: RevisionId,
    /// 父 revision；第一项是当前分支主父，后续项是合并父。
    pub parents: Vec<RevisionId>,
    /// 仓库内单调递增的逻辑序号。
    pub logical_sequence: u64,
    /// 提交元数据。
    pub metadata: RevisionMetadata,
    pub(super) snapshot: Arc<T>,
}

impl<T> Revision<T> {
    /// 借用不可变快照。
    pub fn snapshot(&self) -> &T {
        self.snapshot.as_ref()
    }

    /// 克隆共享快照句柄，不复制快照内容。
    pub fn snapshot_arc(&self) -> Arc<T> {
        Arc::clone(&self.snapshot)
    }
}

/// 一个命名分支及其当前头 revision。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionBranch {
    /// 分支稳定身份。
    pub id: RevisionBranchId,
    /// 用户可见名称。
    pub name: String,
    /// 当前头 revision。
    pub head: RevisionId,
}

/// revision DAG 操作错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevisionError {
    /// revision 已存在。
    DuplicateRevision(RevisionId),
    /// revision 不存在。
    MissingRevision(RevisionId),
    /// 分支已存在。
    DuplicateBranch(RevisionBranchId),
    /// 分支不存在。
    MissingBranch(RevisionBranchId),
    /// 合并父列表包含重复 revision。
    DuplicateParent {
        /// 正在创建的 revision。
        revision_id: RevisionId,
        /// 重复的父 revision。
        parent_id: RevisionId,
    },
    /// 删除操作会使仓库没有任何分支。
    LastBranch,
    /// 逻辑序号已经耗尽。
    SequenceExhausted,
    /// 编辑期间分支头被其他提交移动。
    BranchHeadMoved {
        /// 分支身份。
        branch_id: RevisionBranchId,
        /// 编辑开始时的 revision。
        expected: RevisionId,
        /// 当前 revision。
        actual: RevisionId,
    },
}

/// revision 仓库规模统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RevisionStatistics {
    /// revision 数量。
    pub revision_count: usize,
    /// 分支数量。
    pub branch_count: usize,
    /// 合并 revision 数量。
    pub merge_revision_count: usize,
}
