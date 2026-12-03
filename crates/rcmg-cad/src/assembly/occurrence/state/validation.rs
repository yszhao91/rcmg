use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::assembly::component::ComponentId;
use crate::assembly::configuration::ConfigurationId;

use super::super::AssemblyOccurrenceDag;
use super::{
    OccurrenceOverrideLayer, OccurrenceOverrideScope, OccurrenceStateKey,
    OccurrenceStateStore,
};
use super::super::OccurrencePath;

/// occurrence 状态完整性问题类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OccurrenceStateDiagnosticKind {
    /// 覆写引用了 DAG 中不存在的 occurrence。
    DanglingOccurrence {
        /// 所在覆写层。
        scope: OccurrenceOverrideScope,
        /// 无效 occurrence。
        occurrence_id: ComponentId,
    },
    /// 配置父引用不存在。
    MissingParent {
        /// 子配置。
        configuration_id: ConfigurationId,
        /// 缺失的父配置。
        parent_id: ConfigurationId,
    },
    /// 配置继承图存在环。
    ConfigurationCycle {
        /// 检测到环的配置。
        configuration_id: ConfigurationId,
    },
    /// 活动配置不存在。
    MissingActiveConfiguration {
        /// 缺失配置。
        configuration_id: ConfigurationId,
    },
    /// 路径覆写引用了无效实例路径。
    InvalidPath {
        /// 所在覆写层。
        scope: OccurrenceOverrideScope,
        /// 无效路径。
        path: OccurrencePath,
    },
}

/// 一条稳定、可供 UI 和命令行消费的状态诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OccurrenceStateDiagnostic {
    /// 诊断类型及关联稳定 ID。
    pub kind: OccurrenceStateDiagnosticKind,
}

/// occurrence 状态完整性报告。
#[derive(Debug, Clone, Default)]
pub struct OccurrenceStateValidationReport {
    /// 全部问题；空集合表示通过验证。
    pub diagnostics: Vec<OccurrenceStateDiagnostic>,
}

impl OccurrenceStateValidationReport {
    /// 是否没有发现完整性问题。
    pub fn is_valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

impl OccurrenceStateStore {
    /// 验证覆写引用、活动配置和配置继承图。
    pub fn validate(
        &self,
        dag: &AssemblyOccurrenceDag,
    ) -> OccurrenceStateValidationReport {
        let mut diagnostics = Vec::new();
        validate_layer(dag, OccurrenceOverrideScope::Base, &self.base, &mut diagnostics);
        validate_layer(dag, OccurrenceOverrideScope::Session, &self.session, &mut diagnostics);

        for (id, configuration) in &self.configurations {
            validate_layer(
                dag,
                OccurrenceOverrideScope::Configuration(*id),
                configuration.layer(),
                &mut diagnostics,
            );
            if let Some(parent_id) = configuration.parent
                && !self.configurations.contains_key(&parent_id)
            {
                diagnostics.push(OccurrenceStateDiagnostic {
                    kind: OccurrenceStateDiagnosticKind::MissingParent {
                        configuration_id: *id,
                        parent_id,
                    },
                });
            }
        }

        if let Some(id) = self.active_configuration
            && !self.configurations.contains_key(&id)
        {
            diagnostics.push(OccurrenceStateDiagnostic {
                kind: OccurrenceStateDiagnosticKind::MissingActiveConfiguration {
                    configuration_id: id,
                },
            });
        }
        validate_cycles(self, &mut diagnostics);
        OccurrenceStateValidationReport { diagnostics }
    }
}

fn validate_layer(
    dag: &AssemblyOccurrenceDag,
    scope: OccurrenceOverrideScope,
    layer: &OccurrenceOverrideLayer,
    diagnostics: &mut Vec<OccurrenceStateDiagnostic>,
) {
    for (key, _) in layer.iter() {
        match key {
            OccurrenceStateKey::Definition(occurrence_id)
                if dag.occurrence(*occurrence_id).is_none() => {
                    diagnostics.push(OccurrenceStateDiagnostic {
                        kind: OccurrenceStateDiagnosticKind::DanglingOccurrence {
                            scope,
                            occurrence_id: *occurrence_id,
                        },
                    });
                }
            OccurrenceStateKey::Path(path) if dag.resolve_path(path).is_err() => {
                diagnostics.push(OccurrenceStateDiagnostic {
                    kind: OccurrenceStateDiagnosticKind::InvalidPath {
                        scope,
                        path: path.clone(),
                    },
                });
            }
            _ => {}
        }
    }
}

fn validate_cycles(
    store: &OccurrenceStateStore,
    diagnostics: &mut Vec<OccurrenceStateDiagnostic>,
) {
    let mut reported = BTreeSet::new();
    for start in store.configurations.keys().copied() {
        let mut path = BTreeSet::new();
        let mut cursor = Some(start);
        while let Some(id) = cursor {
            if !path.insert(id) {
                if reported.insert(id) {
                    diagnostics.push(OccurrenceStateDiagnostic {
                        kind: OccurrenceStateDiagnosticKind::ConfigurationCycle {
                            configuration_id: id,
                        },
                    });
                }
                break;
            }
            cursor = store.configurations.get(&id).and_then(|value| value.parent);
        }
    }
}
