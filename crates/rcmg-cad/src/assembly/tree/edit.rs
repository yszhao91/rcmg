use alloc::string::String;

use super::{
    model::AssemblyTree,
    types::{AssemblyNode, TreeError, TreePath},
};
use crate::assembly::{AssemblyId, ComponentId, MateId, PartId};

impl AssemblyTree {
    /// 添加子装配节点。
    pub fn add_sub_assembly(
        &mut self,
        parent_path: &TreePath,
        assembly_id: AssemblyId,
        name: impl Into<String>,
    ) -> Result<TreePath, TreeError> {
        let parent = self.get_node_mut(parent_path)?;
        let AssemblyNode::Assembly { children, .. } = parent else {
            return Err(TreeError::CannotAddChildToComponent);
        };
        let child_path = parent_path.child(children.len());
        children.push(AssemblyNode::Assembly {
            id: assembly_id,
            occurrence_id: None,
            name: name.into(),
            children: Vec::new(),
            mates: Vec::new(),
        });
        self.rebuild_node_index();
        Ok(child_path)
    }

    /// 添加引用共享装配定义的子装配 occurrence。
    pub fn add_sub_assembly_occurrence(
        &mut self,
        parent_path: &TreePath,
        occurrence_id: ComponentId,
        assembly_id: AssemblyId,
        name: impl Into<String>,
    ) -> Result<TreePath, TreeError> {
        let child_path = self.add_sub_assembly_occurrence_unindexed(
            parent_path,
            occurrence_id,
            assembly_id,
            name,
        )?;
        self.rebuild_node_index();
        Ok(child_path)
    }

    pub(in crate::assembly) fn add_sub_assembly_occurrence_unindexed(
        &mut self,
        parent_path: &TreePath,
        occurrence_id: ComponentId,
        assembly_id: AssemblyId,
        name: impl Into<String>,
    ) -> Result<TreePath, TreeError> {
        let parent = self.get_node_mut(parent_path)?;
        let AssemblyNode::Assembly { children, .. } = parent else {
            return Err(TreeError::CannotAddChildToComponent);
        };
        let child_path = parent_path.child(children.len());
        children.push(AssemblyNode::Assembly {
            id: assembly_id,
            occurrence_id: Some(occurrence_id),
            name: name.into(),
            children: Vec::new(),
            mates: Vec::new(),
        });
        Ok(child_path)
    }

    /// 添加引用共享零件定义的组件 occurrence。
    pub fn add_component(
        &mut self,
        parent_path: &TreePath,
        component_id: ComponentId,
        part_id: PartId,
        name: impl Into<String>,
    ) -> Result<TreePath, TreeError> {
        let child_path = self.add_component_unindexed(
            parent_path,
            component_id,
            part_id,
            name,
        )?;
        self.rebuild_node_index();
        Ok(child_path)
    }

    pub(in crate::assembly) fn add_component_unindexed(
        &mut self,
        parent_path: &TreePath,
        component_id: ComponentId,
        part_id: PartId,
        name: impl Into<String>,
    ) -> Result<TreePath, TreeError> {
        let parent = self.get_node_mut(parent_path)?;
        let AssemblyNode::Assembly { children, .. } = parent else {
            return Err(TreeError::CannotAddChildToComponent);
        };
        let child_path = parent_path.child(children.len());
        children.push(AssemblyNode::Component {
            id: component_id,
            part_id,
            name: name.into(),
        });
        Ok(child_path)
    }

    /// 将配合关系登记到装配层级。
    pub fn add_mate_to_assembly(
        &mut self,
        assembly_path: &TreePath,
        mate_id: MateId,
    ) -> Result<(), TreeError> {
        let node = self.get_node_mut(assembly_path)?;
        let AssemblyNode::Assembly { mates, .. } = node else {
            return Err(TreeError::CannotAddMateToComponent);
        };
        mates.push(mate_id);
        Ok(())
    }

    /// 移除非根节点并重建受影响路径索引。
    pub fn remove_node(&mut self, path: &TreePath) -> Result<AssemblyNode, TreeError> {
        if path.is_root() {
            return Err(TreeError::CannotRemoveRoot);
        }
        let parent_path = path.parent().ok_or(TreeError::InvalidPath)?;
        let index = path.indices.last().copied().ok_or(TreeError::InvalidPath)?;
        let removed = {
            let parent = self.get_node_mut(&parent_path)?;
            let AssemblyNode::Assembly { children, .. } = parent else {
                return Err(TreeError::InvalidPath);
            };
            if index >= children.len() {
                return Err(TreeError::InvalidPath);
            }
            children.remove(index)
        };
        self.rebuild_node_index();
        Ok(removed)
    }
}
