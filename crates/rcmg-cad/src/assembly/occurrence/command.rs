//! occurrence DAG 可重放命令与原子批执行。

use super::{
    dag::AssemblyOccurrenceDag,
    super::{AssemblyId, ComponentId},
    transaction::{OccurrenceDagCommitError, OccurrenceDagCommitReport},
    types::{AssemblyOccurrence, OccurrenceDagError, OccurrenceTarget},
};

/// occurrence DAG 的稳定编辑命令。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OccurrenceDagCommand {
    /// 登记共享装配定义。
    AddAssemblyDefinition {
        /// 装配定义 ID。
        id: AssemblyId,
    },
    /// 删除未使用的共享装配定义。
    RemoveAssemblyDefinition {
        /// 装配定义 ID。
        id: AssemblyId,
    },
    /// 添加零件或子装配 occurrence。
    AddOccurrence {
        /// occurrence 稳定 ID。
        id: ComponentId,
        /// owner 装配定义。
        owner: AssemblyId,
        /// 共享目标定义。
        target: OccurrenceTarget,
    },
    /// 删除 occurrence 链接。
    RemoveOccurrence {
        /// occurrence 稳定 ID。
        id: ComponentId,
    },
}

impl OccurrenceDagCommand {
    /// 面向 CLI、AI 和审计日志的稳定命令键。
    pub const fn key(self) -> &'static str {
        match self {
            Self::AddAssemblyDefinition { .. } => "assembly.definition.add",
            Self::RemoveAssemblyDefinition { .. } => "assembly.definition.remove",
            Self::AddOccurrence { .. } => "assembly.occurrence.add",
            Self::RemoveOccurrence { .. } => "assembly.occurrence.remove",
        }
    }

    /// 对指定 DAG 执行单条命令。
    pub fn apply(self, dag: &mut AssemblyOccurrenceDag) -> Result<(), OccurrenceDagError> {
        match self {
            Self::AddAssemblyDefinition { id } => dag.add_assembly_definition(id),
            Self::RemoveAssemblyDefinition { id } => dag.remove_assembly_definition(id),
            Self::AddOccurrence { id, owner, target } => dag.add_occurrence(
                AssemblyOccurrence { id, owner, target },
            ),
            Self::RemoveOccurrence { id } => dag.remove_occurrence(id).map(|_| ()),
        }
    }
}

/// occurrence 命令批执行错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OccurrenceDagCommandBatchError {
    /// 某条命令执行失败。
    Command {
        /// 从零开始的命令序号。
        index: usize,
        /// 失败命令。
        command: OccurrenceDagCommand,
        /// DAG 领域错误。
        source: OccurrenceDagError,
    },
    /// 最终提交验证失败。
    Commit(OccurrenceDagCommitError),
}

/// 成功 occurrence 命令批报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceDagCommandBatchReport {
    /// 执行命令数量。
    pub command_count: usize,
    /// 原子提交报告。
    pub commit: OccurrenceDagCommitReport,
}

/// 在单个 DAG 事务中执行完整命令批。
pub fn apply_occurrence_dag_commands(
    dag: &mut AssemblyOccurrenceDag,
    commands: &[OccurrenceDagCommand],
) -> Result<OccurrenceDagCommandBatchReport, OccurrenceDagCommandBatchError> {
    let mut transaction = dag.transaction();
    for (index, command) in commands.iter().copied().enumerate() {
        command.apply(transaction.staged_mut()).map_err(|source| {
            OccurrenceDagCommandBatchError::Command { index, command, source }
        })?;
    }
    let commit = transaction.commit().map_err(OccurrenceDagCommandBatchError::Commit)?;
    Ok(OccurrenceDagCommandBatchReport {
        command_count: commands.len(),
        commit,
    })
}
