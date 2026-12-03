//! 零件库、组件实例和局部配合几何操作。

use rcmg_geometry::CoordinateSystem;
use crate::assembly::{
    AssemblyError, AssemblyResult, ComponentId, ComponentInstance, GeometryData,
    TreePath,
};
use crate::assembly::tree::NodeId;
use super::{model::{Assembly, PartId}, reference::PartReference};

impl Assembly {
    /// 注册零件定义。
    pub fn add_part_to_library(&mut self, id: PartId, reference: PartReference) {
        self.part_library.insert(id, reference);
    }
    /// 查询零件定义。
    pub fn get_part_reference(&self, id: PartId) -> Option<&PartReference> { self.part_library.get(&id) }
    /// 在根装配中创建组件实例。
    pub fn add_component(&mut self, name: impl Into<alloc::string::String>, part: PartId)
        -> AssemblyResult<ComponentId> {
        self.add_component_to_assembly(&TreePath::root(), name, part)
    }
    /// 在指定子装配中创建组件实例。
    pub fn add_component_to_assembly(&mut self, parent: &TreePath,
        name: impl Into<alloc::string::String>, part: PartId) -> AssemblyResult<ComponentId> {
        if !self.part_library.contains_key(&part) { return Err(AssemblyError::InvalidPartReference(part)); }
        let id = ComponentId::new(self.next_component_id);
        self.next_component_id += 1;
        let component = ComponentInstance::new(id, name, part);
        self.tree.add_component(parent, id, part, component.name.clone())
            .map_err(|error| AssemblyError::Other(alloc::format!("树操作失败: {error:?}")))?;
        self.components.insert(id, component);
        Ok(id)
    }
    /// 反序列化时按稳定标识恢复组件。
    pub(crate) fn restore_component_record(&mut self, id: ComponentId,
        name: impl Into<alloc::string::String>, part: PartId) -> AssemblyResult<()> {
        if self.components.contains_key(&id) {
            return Err(AssemblyError::Other("组件标识重复".into()));
        }
        if !self.part_library.contains_key(&part) { return Err(AssemblyError::InvalidPartReference(part)); }
        self.components.insert(id, ComponentInstance::new(id, name, part));
        self.next_component_id = self.next_component_id.max(id.raw().saturating_add(1));
        Ok(())
    }
    /// 查询组件。
    pub fn get_component(&self, id: ComponentId) -> Option<&ComponentInstance> { self.components.get(&id) }
    /// 可变查询组件。
    pub fn get_component_mut(&mut self, id: ComponentId) -> Option<&mut ComponentInstance> { self.components.get_mut(&id) }
    /// 注册组件局部坐标中的解析配合几何。
    pub fn set_mate_entity_geometry(&mut self, component: ComponentId, entity: u64,
        geometry: GeometryData) -> AssemblyResult<()> {
        if !self.components.contains_key(&component) { return Err(AssemblyError::ComponentNotFound(component)); }
        self.mate_geometry.insert((component, entity), geometry);
        Ok(())
    }
    /// 查询组件局部解析配合几何。
    pub fn get_mate_entity_geometry(&self, component: ComponentId, entity: u64) -> Option<&GeometryData> {
        self.mate_geometry.get(&(component, entity))
    }
    /// 固定组件。
    pub fn fix_component(&mut self, id: ComponentId) -> AssemblyResult<()> {
        self.components.get_mut(&id).ok_or(AssemblyError::ComponentNotFound(id))?.fix(); Ok(())
    }
    /// 取消固定组件。
    pub fn unfix_component(&mut self, id: ComponentId) -> AssemblyResult<()> {
        self.components.get_mut(&id).ok_or(AssemblyError::ComponentNotFound(id))?.unfix(); Ok(())
    }
    /// 设置组件局部变换。
    pub fn set_component_transform(&mut self, id: ComponentId, transform: CoordinateSystem) -> AssemblyResult<()> {
        self.components.get_mut(&id).ok_or(AssemblyError::ComponentNotFound(id))?.transform = transform; Ok(())
    }
    /// 获取组件局部变换。
    pub fn get_component_transform(&self, id: ComponentId) -> AssemblyResult<CoordinateSystem> {
        Ok(self.components.get(&id).ok_or(AssemblyError::ComponentNotFound(id))?.transform)
    }
    /// 获取组件世界变换。
    pub fn get_component_world_transform(&self, id: ComponentId) -> AssemblyResult<CoordinateSystem> {
        let path = self.tree.find_node(NodeId::Component(id)).ok_or(AssemblyError::ComponentNotFound(id))?;
        self.tree.compute_world_transform(path, |node| match node {
            NodeId::Component(value) | NodeId::AssemblyOccurrence(value) => {
                self.components.get(&value).map(|item| item.transform)
            }
            NodeId::Assembly(_) => Some(CoordinateSystem::identity()),
        }).map_err(|error| AssemblyError::Other(alloc::format!("计算世界变换失败: {error:?}")))
    }
}
