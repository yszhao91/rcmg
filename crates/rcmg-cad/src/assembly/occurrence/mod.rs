//! 共享定义与实例身份分离的装配 occurrence DAG。

mod command;
mod dag;
pub mod evaluation;
mod projection;
mod query;
pub mod state;
pub mod versioned;
mod transaction;
mod types;
mod validation;

pub use command::{
    OccurrenceDagCommand, OccurrenceDagCommandBatchError,
    OccurrenceDagCommandBatchReport, apply_occurrence_dag_commands,
};
pub use dag::AssemblyOccurrenceDag;
pub use projection::OccurrenceTreeProjectionError;
pub use transaction::{
    OccurrenceDagCommitError, OccurrenceDagCommitReport, OccurrenceDagTransaction,
};
pub use types::{
    AssemblyOccurrence, OccurrenceDagError, OccurrenceDagStatistics,
    OccurrencePath, OccurrenceTarget,
};
pub use validation::{
    OccurrenceValidationEntity, OccurrenceValidationIssue,
    OccurrenceValidationIssueKind, OccurrenceValidationReport,
};

#[cfg(test)]
mod tests;
