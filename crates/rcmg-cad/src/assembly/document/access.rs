//! 序列化和只读工具使用的受控遍历接口。

use crate::assembly::{AssemblyFeature, ComponentId, ComponentInstance, Configuration,
    ConfigurationId, MateConstraint, MateId, AssemblySequence, AssemblySequenceId};
use super::{model::{Assembly, PartId}, reference::PartReference};

impl Assembly {
    /// 遍历零件引用库。
    pub fn part_library_iter(&self) -> impl Iterator<Item = (&PartId, &PartReference)> { self.part_library.iter() }
    /// 遍历组件实例。
    pub fn components_iter(&self) -> impl Iterator<Item = (&ComponentId, &ComponentInstance)> { self.components.iter() }
    /// 遍历配合约束。
    pub fn mates_iter(&self) -> impl Iterator<Item = (&MateId, &MateConstraint)> { self.mates.iter() }
    /// 遍历装配特征。
    pub fn features_iter(&self) -> impl Iterator<Item = &AssemblyFeature> { self.features.iter() }
    /// 遍历配置。
    pub fn configurations_iter(&self) -> impl Iterator<Item = (&ConfigurationId, &Configuration)> { self.configurations.iter() }
    /// 返回活动配置标识。
    pub fn active_configuration(&self) -> Option<ConfigurationId> { self.active_configuration }
    /// 遍历装配工艺序列。
    pub fn sequences_iter(&self) -> impl Iterator<Item = (&AssemblySequenceId, &AssemblySequence)> {
        self.sequences.iter()
    }
}
