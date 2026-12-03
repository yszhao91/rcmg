//! 装配文档聚合根与稳定标识。

use alloc::{collections::BTreeMap, string::String, vec::Vec};

use crate::assembly::{
    AssemblyFeature, AssemblyTree, ComponentId, ComponentInstance, Configuration,
    ConfigurationId, GeometryData, MateConstraint, MateId, MateReferenceState, AssemblySequence,
    AssemblySequenceId,
};

use super::{metadata::AssemblyMetadata, reference::PartReference};

/// 装配体稳定标识。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AssemblyId(pub u64);

impl AssemblyId {
    /// 从持久化整数创建标识。
    pub fn new(id: u64) -> Self { Self(id) }
    /// 返回持久化整数。
    pub fn raw(&self) -> u64 { self.0 }
}

/// 零件定义稳定标识。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartId(pub u64);

impl PartId {
    /// 从持久化整数创建标识。
    pub fn new(id: u64) -> Self { Self(id) }
    /// 返回持久化整数。
    pub fn raw(&self) -> u64 { self.0 }
}

/// 持有装配文档全部一致性状态的聚合根。
#[derive(Debug, Clone)]
pub struct Assembly {
    /// 装配标识。
    pub id: AssemblyId,
    /// 用户可编辑名称。
    pub name: String,
    /// 装配层级树。
    pub tree: AssemblyTree,
    pub(super) part_library: BTreeMap<PartId, PartReference>,
    pub(super) components: BTreeMap<ComponentId, ComponentInstance>,
    pub(super) mates: BTreeMap<MateId, MateConstraint>,
    pub(super) mate_reference_states: BTreeMap<MateId, MateReferenceState>,
    pub(super) mate_geometry: BTreeMap<(ComponentId, u64), GeometryData>,
    pub(super) features: Vec<AssemblyFeature>,
    pub(super) configurations: BTreeMap<ConfigurationId, Configuration>,
    pub(super) active_configuration: Option<ConfigurationId>,
    pub(super) sequences: BTreeMap<AssemblySequenceId, AssemblySequence>,
    pub(super) next_component_id: u64,
    pub(super) next_mate_id: u64,
    pub(super) next_config_id: u64,
    pub(super) next_sequence_id: u64,
    /// 文档元数据。
    pub metadata: AssemblyMetadata,
}

impl Assembly {
    /// 创建空装配文档。
    pub fn new(name: impl Into<String>) -> Self {
        let id = AssemblyId::new(1);
        let name = name.into();
        Self {
            id,
            tree: AssemblyTree::new(id, name.clone()),
            name,
            part_library: BTreeMap::new(),
            components: BTreeMap::new(),
            mates: BTreeMap::new(),
            mate_reference_states: BTreeMap::new(),
            mate_geometry: BTreeMap::new(),
            features: Vec::new(),
            configurations: BTreeMap::new(),
            active_configuration: None,
            sequences: BTreeMap::new(),
            next_component_id: 1,
            next_mate_id: 1,
            next_config_id: 1,
            next_sequence_id: 1,
            metadata: AssemblyMetadata::default(),
        }
    }

    /// 反序列化完成后原子替换层级树。
    pub(crate) fn restore_tree(&mut self, tree: AssemblyTree) {
        if let crate::assembly::AssemblyNode::Assembly { id, name, .. } = &tree.root {
            self.id = *id;
            self.name = name.clone();
        }
        self.tree = tree;
    }
}
