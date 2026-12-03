use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use crate::assembly::component::ComponentId;
use crate::assembly::configuration::ConfigurationId;

use super::super::AssemblyOccurrenceDag;
use super::{
    OccurrenceOverride, OccurrenceOverrideLayer, OccurrenceOverrideScope,
    OccurrenceStateError, OccurrenceStateStatistics, ResolvedOccurrenceState,
};

/// 一个命名配置及其 occurrence 覆写层。
#[derive(Debug, Clone)]
pub struct OccurrenceConfigurationOverride {
    /// 稳定配置身份。
    pub id: ConfigurationId,
    /// 用户可见名称。
    pub name: String,
    /// 可选父配置；解析时父配置先于当前配置应用。
    pub parent: Option<ConfigurationId>,
    layer: OccurrenceOverrideLayer,
}

impl OccurrenceConfigurationOverride {
    /// 只读访问配置覆写层。
    pub fn layer(&self) -> &OccurrenceOverrideLayer {
        &self.layer
    }
}

/// occurrence 基础、配置和临时会话状态的权威仓库。
#[derive(Debug, Clone, Default)]
pub struct OccurrenceStateStore {
    pub(super) base: OccurrenceOverrideLayer,
    pub(super) configurations: BTreeMap<ConfigurationId, OccurrenceConfigurationOverride>,
    pub(super) active_configuration: Option<ConfigurationId>,
    pub(super) session: OccurrenceOverrideLayer,
}

impl OccurrenceStateStore {
    /// 创建空状态仓库。
    pub fn new() -> Self {
        Self::default()
    }

    /// 查询基础实例层。
    pub fn base_layer(&self) -> &OccurrenceOverrideLayer {
        &self.base
    }

    /// 查询会话临时层。
    pub fn session_layer(&self) -> &OccurrenceOverrideLayer {
        &self.session
    }

    /// 查询活动配置。
    pub fn active_configuration(&self) -> Option<ConfigurationId> {
        self.active_configuration
    }

    /// 查询指定配置。
    pub fn configuration(
        &self,
        id: ConfigurationId,
    ) -> Option<&OccurrenceConfigurationOverride> {
        self.configurations.get(&id)
    }

    /// 按稳定 ID 顺序遍历配置。
    pub fn configurations(
        &self,
    ) -> impl Iterator<Item = &OccurrenceConfigurationOverride> {
        self.configurations.values()
    }

    /// 新增配置，并在写入前验证父配置。
    pub fn add_configuration(
        &mut self,
        id: ConfigurationId,
        name: impl Into<String>,
        parent: Option<ConfigurationId>,
    ) -> Result<(), OccurrenceStateError> {
        if self.configurations.contains_key(&id) {
            return Err(OccurrenceStateError::DuplicateConfiguration(id));
        }
        if let Some(parent_id) = parent
            && !self.configurations.contains_key(&parent_id)
        {
            return Err(OccurrenceStateError::MissingParentConfiguration(parent_id));
        }
        self.configurations.insert(id, OccurrenceConfigurationOverride {
            id,
            name: name.into(),
            parent,
            layer: OccurrenceOverrideLayer::new(),
        });
        Ok(())
    }

    /// 删除无子配置引用且不是活动项的配置。
    pub fn remove_configuration(
        &mut self,
        id: ConfigurationId,
    ) -> Result<OccurrenceConfigurationOverride, OccurrenceStateError> {
        if !self.configurations.contains_key(&id) {
            return Err(OccurrenceStateError::MissingConfiguration(id));
        }
        if self.active_configuration == Some(id) {
            return Err(OccurrenceStateError::ActiveConfiguration(id));
        }
        if self.configurations.values().any(|config| config.parent == Some(id)) {
            return Err(OccurrenceStateError::ConfigurationHasChildren(id));
        }
        Ok(self.configurations.remove(&id).expect("配置存在性已检查"))
    }

    /// 修改配置的用户可见名称。
    pub fn rename_configuration(
        &mut self,
        id: ConfigurationId,
        name: impl Into<String>,
    ) -> Result<(), OccurrenceStateError> {
        let configuration = self.configurations
            .get_mut(&id)
            .ok_or(OccurrenceStateError::MissingConfiguration(id))?;
        configuration.name = name.into();
        Ok(())
    }

    /// 修改配置继承关系，并在写入前拒绝自引用和间接环。
    pub fn set_configuration_parent(
        &mut self,
        id: ConfigurationId,
        parent: Option<ConfigurationId>,
    ) -> Result<(), OccurrenceStateError> {
        if !self.configurations.contains_key(&id) {
            return Err(OccurrenceStateError::MissingConfiguration(id));
        }
        if let Some(parent_id) = parent {
            if !self.configurations.contains_key(&parent_id) {
                return Err(OccurrenceStateError::MissingParentConfiguration(parent_id));
            }
            let mut visited = BTreeSet::new();
            let mut cursor = Some(parent_id);
            while let Some(current) = cursor {
                if current == id || !visited.insert(current) {
                    return Err(OccurrenceStateError::ConfigurationCycle(id));
                }
                cursor = self.configurations.get(&current).and_then(|value| value.parent);
            }
        }
        self.configurations.get_mut(&id)
            .expect("配置存在性已检查")
            .parent = parent;
        Ok(())
    }

    /// 切换活动配置；`None` 表示只使用基础和会话层。
    pub fn set_active_configuration(
        &mut self,
        id: Option<ConfigurationId>,
    ) -> Result<(), OccurrenceStateError> {
        if let Some(id) = id
            && !self.configurations.contains_key(&id)
        {
            return Err(OccurrenceStateError::MissingConfiguration(id));
        }
        self.active_configuration = id;
        Ok(())
    }

    /// 写入指定层。所有 occurrence 身份必须先存在于 DAG。
    pub fn set_override(
        &mut self,
        dag: &AssemblyOccurrenceDag,
        scope: OccurrenceOverrideScope,
        occurrence_id: ComponentId,
        value: OccurrenceOverride,
    ) -> Result<Option<OccurrenceOverride>, OccurrenceStateError> {
        if dag.occurrence(occurrence_id).is_none() {
            return Err(OccurrenceStateError::UnknownOccurrence(occurrence_id));
        }
        Ok(self.layer_mut(scope)?.set(occurrence_id, value))
    }

    /// 清除指定层中的 occurrence 覆写。
    pub fn clear_override(
        &mut self,
        scope: OccurrenceOverrideScope,
        occurrence_id: ComponentId,
    ) -> Result<Option<OccurrenceOverride>, OccurrenceStateError> {
        Ok(self.layer_mut(scope)?.clear(occurrence_id))
    }

    /// 清空最高优先级的会话临时覆写。
    pub fn clear_session_overrides(&mut self) {
        self.session = OccurrenceOverrideLayer::new();
    }

    /// 按固定优先级解析 occurrence 有效状态。
    pub fn resolve(
        &self,
        dag: &AssemblyOccurrenceDag,
        occurrence_id: ComponentId,
    ) -> Result<ResolvedOccurrenceState, OccurrenceStateError> {
        if dag.occurrence(occurrence_id).is_none() {
            return Err(OccurrenceStateError::UnknownOccurrence(occurrence_id));
        }
        let mut resolved = ResolvedOccurrenceState::new(occurrence_id);
        if let Some(value) = self.base.get(occurrence_id) {
            resolved.apply(value);
        }
        for configuration_id in self.configuration_chain()? {
            let configuration = self.configurations
                .get(&configuration_id)
                .ok_or(OccurrenceStateError::MissingConfiguration(configuration_id))?;
            if let Some(value) = configuration.layer.get(occurrence_id) {
                resolved.apply(value);
            }
        }
        if let Some(value) = self.session.get(occurrence_id) {
            resolved.apply(value);
        }
        Ok(resolved)
    }

    /// 返回仓库规模统计。
    pub fn statistics(&self) -> OccurrenceStateStatistics {
        OccurrenceStateStatistics {
            configuration_count: self.configurations.len(),
            base_override_count: self.base.len(),
            configuration_override_count: self.configurations.values()
                .map(|configuration| configuration.layer.len())
                .sum(),
            session_override_count: self.session.len(),
        }
    }

    pub(super) fn layer_mut(
        &mut self,
        scope: OccurrenceOverrideScope,
    ) -> Result<&mut OccurrenceOverrideLayer, OccurrenceStateError> {
        match scope {
            OccurrenceOverrideScope::Base => Ok(&mut self.base),
            OccurrenceOverrideScope::Session => Ok(&mut self.session),
            OccurrenceOverrideScope::Configuration(id) => self.configurations
                .get_mut(&id)
                .map(|configuration| &mut configuration.layer)
                .ok_or(OccurrenceStateError::MissingConfiguration(id)),
        }
    }

    pub(super) fn configuration_chain(
        &self,
    ) -> Result<Vec<ConfigurationId>, OccurrenceStateError> {
        let mut chain = Vec::new();
        let mut visited = BTreeSet::new();
        let mut cursor = self.active_configuration;
        while let Some(id) = cursor {
            if !visited.insert(id) {
                return Err(OccurrenceStateError::ConfigurationCycle(id));
            }
            let configuration = self.configurations
                .get(&id)
                .ok_or(OccurrenceStateError::MissingConfiguration(id))?;
            chain.push(id);
            cursor = configuration.parent;
        }
        chain.reverse();
        Ok(chain)
    }
}
