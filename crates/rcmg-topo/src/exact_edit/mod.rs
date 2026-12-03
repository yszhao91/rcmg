//! 精确 B-Rep 的原子事务和可回放类型化结构命令。

mod command;
mod transaction;
mod types;

pub use command::{
    ExactBRepCommand, ExactBRepCommandBatchError, ExactBRepCommandBatchReport,
    ExactBRepCommandError, apply_exact_brep_commands,
};
pub use transaction::ExactBRepTransaction;
pub use types::{ExactBRepCommitError, ExactBRepCommitReport, ExactBRepCounts};

#[cfg(test)]
mod tests;
