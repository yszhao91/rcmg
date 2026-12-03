use alloc::string::String;

use crate::assembly::component::ComponentId;
use crate::assembly::configuration::ConfigurationId;

use super::super::AssemblyOccurrenceDag;
use super::super::OccurrencePath;
use super::{
    OccurrenceOverride, OccurrenceOverrideScope, OccurrenceStateError,
    OccurrenceStateStatistics, OccurrenceStateStore, OccurrenceStateValidationReport,
};

/// 可由 CLI、AI、UI 和回放系统共同提交的 occurrence 状态命令。
#[derive(Debug, Clone)]
pub enum OccurrenceStateCommand {
    /// 新增命名配置。
    AddConfiguration {
        /// 配置身份。
        id: ConfigurationId,
        /// 用户可见名称。
        name: String,
        /// 可选父配置。
        parent: Option<ConfigurationId>,
    },
    /// 删除配置。
    RemoveConfiguration {
        /// 配置身份。
        id: ConfigurationId,
    },
    /// 修改配置名称。
    RenameConfiguration {
        /// 配置身份。
        id: ConfigurationId,
        /// 新名称。
        name: String,
    },
    /// 修改配置继承关系。
    SetConfigurationParent {
        /// 配置身份。
        id: ConfigurationId,
        /// 新父配置；`None` 表示成为根配置。
        parent: Option<ConfigurationId>,
    },
    /// 切换活动配置。
    SetActiveConfiguration {
        /// `None` 表示停用配置层。
        id: Option<ConfigurationId>,
    },
    /// 写入完整 occurrence 覆写。
    SetOverride {
        /// 目标层。
        scope: OccurrenceOverrideScope,
        /// occurrence 身份。
        occurrence_id: ComponentId,
        /// 完整覆写值。
        value: OccurrenceOverride,
    },
    /// 清除 occurrence 在指定层的覆写。
    ClearOverride {
        /// 目标层。
        scope: OccurrenceOverrideScope,
        /// occurrence 身份。
        occurrence_id: ComponentId,
    },
    /// 写入具体展开路径的覆写。
    SetPathOverride {
        /// 目标层。
        scope: OccurrenceOverrideScope,
        /// 稳定实例路径。
        path: OccurrencePath,
        /// 完整覆写值。
        value: OccurrenceOverride,
    },
    /// 清除具体展开路径的覆写。
    ClearPathOverride {
        /// 目标层。
        scope: OccurrenceOverrideScope,
        /// 稳定实例路径。
        path: OccurrencePath,
    },
    /// 清空所有会话临时覆写。
    ClearSessionOverrides,
}

/// 原子命令批次失败。
#[derive(Debug, Clone)]
pub enum OccurrenceStateCommandBatchError {
    /// 指定命令未通过局部规则检查。
    Command {
        /// 从零开始的命令位置。
        index: usize,
        /// 失败原因。
        source: OccurrenceStateError,
    },
    /// 完整批次产生了悬空引用或无效配置图。
    InvalidState {
        /// 完整诊断报告。
        report: OccurrenceStateValidationReport,
    },
}

/// 成功应用命令批次后的报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceStateCommandBatchReport {
    /// 应用的命令数量。
    pub applied_commands: usize,
    /// 修改前规模。
    pub before: OccurrenceStateStatistics,
    /// 修改后规模。
    pub after: OccurrenceStateStatistics,
}

/// 在隔离副本中应用类型化命令，并在完整验证后原子提交。
pub fn apply_occurrence_state_commands(
    target: &mut OccurrenceStateStore,
    dag: &AssemblyOccurrenceDag,
    commands: impl IntoIterator<Item = OccurrenceStateCommand>,
) -> Result<OccurrenceStateCommandBatchReport, OccurrenceStateCommandBatchError> {
    let before = target.statistics();
    let mut working = target.clone();
    let mut applied_commands = 0;
    for (index, command) in commands.into_iter().enumerate() {
        apply_command(&mut working, dag, command)
            .map_err(|source| OccurrenceStateCommandBatchError::Command { index, source })?;
        applied_commands += 1;
    }
    let validation = working.validate(dag);
    if !validation.is_valid() {
        return Err(OccurrenceStateCommandBatchError::InvalidState { report: validation });
    }
    let after = working.statistics();
    *target = working;
    Ok(OccurrenceStateCommandBatchReport { applied_commands, before, after })
}

fn apply_command(
    store: &mut OccurrenceStateStore,
    dag: &AssemblyOccurrenceDag,
    command: OccurrenceStateCommand,
) -> Result<(), OccurrenceStateError> {
    match command {
        OccurrenceStateCommand::AddConfiguration { id, name, parent } => {
            store.add_configuration(id, name, parent)
        }
        OccurrenceStateCommand::RemoveConfiguration { id } => {
            store.remove_configuration(id).map(|_| ())
        }
        OccurrenceStateCommand::RenameConfiguration { id, name } => {
            store.rename_configuration(id, name)
        }
        OccurrenceStateCommand::SetConfigurationParent { id, parent } => {
            store.set_configuration_parent(id, parent)
        }
        OccurrenceStateCommand::SetActiveConfiguration { id } => {
            store.set_active_configuration(id)
        }
        OccurrenceStateCommand::SetOverride { scope, occurrence_id, value } => {
            store.set_override(dag, scope, occurrence_id, value).map(|_| ())
        }
        OccurrenceStateCommand::ClearOverride { scope, occurrence_id } => {
            if dag.occurrence(occurrence_id).is_none() {
                return Err(OccurrenceStateError::UnknownOccurrence(occurrence_id));
            }
            store.clear_override(scope, occurrence_id).map(|_| ())
        }
        OccurrenceStateCommand::SetPathOverride { scope, path, value } => {
            store.set_path_override(dag, scope, path, value).map(|_| ())
        }
        OccurrenceStateCommand::ClearPathOverride { scope, path } => {
            if dag.resolve_path(&path).is_err() {
                return Err(OccurrenceStateError::InvalidPath(path));
            }
            store.clear_path_override(scope, &path).map(|_| ())
        }
        OccurrenceStateCommand::ClearSessionOverrides => {
            store.clear_session_overrides();
            Ok(())
        }
    }
}
