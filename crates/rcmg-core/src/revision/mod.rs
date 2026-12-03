//! 通用不可变快照与 revision DAG。
//!
//! 该模块只管理版本身份、结构共享、分支和父子关系，不解释 CAD、草图或缓存语义。

extern crate alloc;

pub mod cache;
mod dag;
mod edit;
mod query;
mod types;
mod validation;

pub use dag::RevisionDag;
pub use edit::RevisionEdit;
pub use types::{
    Revision, RevisionBranch, RevisionBranchId, RevisionError, RevisionId, RevisionMetadata,
    RevisionStatistics,
};
pub use validation::{
    RevisionValidationIssue, RevisionValidationIssueKind, RevisionValidationReport,
};

#[cfg(test)]
mod tests;
