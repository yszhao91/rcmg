//! 装配配置生命周期操作。

use crate::assembly::{
    AssemblyError, AssemblyResult, ComponentId, Configuration, ConfigurationId, MateId,
};
use super::model::Assembly;

impl Assembly {
    /// 创建配置。
    pub fn create_configuration(&mut self, name: impl Into<alloc::string::String>) -> ConfigurationId {
        let id = ConfigurationId::new(self.next_config_id);
        self.next_config_id += 1;
        self.configurations.insert(id, Configuration::new(id, name));
        id
    }
    /// 激活配置。
    pub fn activate_configuration(&mut self, id: ConfigurationId) -> AssemblyResult<()> {
        if !self.configurations.contains_key(&id) {
            return Err(AssemblyError::ConfigurationError(alloc::format!("配置不存在: {id:?}")));
        }
        self.active_configuration = Some(id);
        Ok(())
    }
    /// 返回当前激活配置。
    pub fn get_active_configuration(&self) -> Option<&Configuration> {
        self.active_configuration.and_then(|id| self.configurations.get(&id))
    }
    /// 查询指定配置。
    pub fn get_configuration(&self, id: ConfigurationId) -> Option<&Configuration> {
        self.configurations.get(&id)
    }
    /// 判断组件在基础状态与指定配置叠加后是否被抑制。
    ///
    /// `configuration` 为空表示只使用组件基础状态，不隐式选择活动配置。
    pub fn is_component_suppressed_for_configuration(
        &self,
        id: ComponentId,
        configuration: Option<ConfigurationId>,
    ) -> bool {
        self.components.get(&id).is_none_or(|component| component.is_suppressed)
            || configuration
                .and_then(|value| self.configurations.get(&value))
                .is_some_and(|value| value.is_component_suppressed(id))
    }
    /// 判断组件在基础状态与活动配置叠加后是否被抑制。
    pub fn is_component_effectively_suppressed(&self, id: ComponentId) -> bool {
        self.is_component_suppressed_for_configuration(id, self.active_configuration)
    }
    /// 判断组件是否参与当前配置的装配求解。
    pub fn component_participates_in_active_solve(&self, id: ComponentId) -> bool {
        self.components.get(&id).is_some_and(|component| {
            !self.is_component_effectively_suppressed(id)
                && !component.is_fixed
                && !component.is_reference
        })
    }
    /// 判断配合在自身状态、活动配置和关联组件状态叠加后是否有效。
    pub fn is_mate_effectively_enabled(&self, id: MateId) -> bool {
        self.is_mate_enabled_for_configuration(id, self.active_configuration)
    }
    /// 判断配合在自身状态、指定配置和关联组件状态叠加后是否有效。
    pub fn is_mate_enabled_for_configuration(
        &self,
        id: MateId,
        configuration: Option<ConfigurationId>,
    ) -> bool {
        let Some(mate) = self.mates.get(&id) else { return false };
        mate.enabled
            && !configuration
                .and_then(|value| self.configurations.get(&value))
                .is_some_and(|value| value.is_mate_suppressed(id))
            && mate.entities.iter().all(|entity| {
                !self.is_component_suppressed_for_configuration(
                    entity.component_id(), configuration,
                )
            })
    }
    /// 反序列化时按稳定标识恢复配置。
    pub(crate) fn restore_configuration(&mut self, configuration: Configuration) -> AssemblyResult<()> {
        if self.configurations.contains_key(&configuration.id) {
            return Err(AssemblyError::ConfigurationError("配置标识重复".into()));
        }
        let id = configuration.id;
        self.configurations.insert(id, configuration);
        self.next_config_id = self.next_config_id.max(id.raw().saturating_add(1));
        Ok(())
    }
}
