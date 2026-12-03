//! 专业装配与拆卸工艺序列。

mod model;
mod schedule;
mod validation;

pub use model::{
    AssemblySequence, AssemblySequenceDirection, AssemblySequenceId, AssemblyStep,
    AssemblyStepId, AssemblyStepKind,
};
pub use schedule::{
    AssemblyScheduleEntry, AssemblySequenceSchedule, AssemblySequenceScheduleError,
};
pub use validation::{
    AssemblySequenceDiagnostic, AssemblySequenceDiagnosticCode, AssemblySequenceSeverity,
    AssemblySequenceValidation,
};

#[cfg(test)]
mod tests;
