//! occurrence DAG 与实例状态的版本化领域文档。

mod document;
mod types;

pub use document::{OccurrenceDocumentEdit, VersionedOccurrenceDocument};
pub use types::{
    OccurrenceRevisionAspect, OccurrenceRevisionChangeSet,
    OccurrenceRevisionCommitReport, VersionedOccurrenceError, VersionedOccurrenceSnapshot,
};
