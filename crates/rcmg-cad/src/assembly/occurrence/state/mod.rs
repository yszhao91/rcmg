//! occurrence 独立实例状态、配置覆写与事务命令。
//!
//! 本模块不拥有装配定义和 occurrence 身份。结构身份由
//! [`super::AssemblyOccurrenceDag`] 统一管理，状态按“基础、配置、会话”分层解析。

mod command;
mod compatibility;
mod layer;
mod path_state;
mod store;
mod transaction;
mod types;
mod validation;

pub use command::{
    OccurrenceStateCommand, OccurrenceStateCommandBatchError,
    OccurrenceStateCommandBatchReport, apply_occurrence_state_commands,
};
pub use layer::OccurrenceOverrideLayer;
pub use store::{OccurrenceConfigurationOverride, OccurrenceStateStore};
pub use transaction::{
    OccurrenceStateCommitError, OccurrenceStateCommitReport, OccurrenceStateTransaction,
};
pub use types::{
    OccurrenceAppearance, OccurrenceOverride, OccurrenceOverrideScope,
    OccurrenceStateError, OccurrenceStateKey, OccurrenceStateStatistics, OccurrenceSuppression,
    OccurrenceVisibility, ResolvedOccurrenceState,
};
pub use validation::{
    OccurrenceStateDiagnostic, OccurrenceStateDiagnosticKind,
    OccurrenceStateValidationReport,
};

#[cfg(test)]
mod tests;
