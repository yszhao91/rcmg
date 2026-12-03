use alloc::{string::String, vec::Vec};

use super::super::{AssemblyId, ComponentId, MateId, PartId};

/// 装配树节点。
#[derive(Debug, Clone)]
pub enum AssemblyNode {
    /// 装配体节点。
    Assembly {
        /// 装配体 ID。
        id: AssemblyId,
        /// 根节点为空；子装配实例保存 occurrence ID。
        occurrence_id: Option<ComponentId>,
        /// 装配体名称。
        name: String,
        /// 子节点。
        children: Vec<AssemblyNode>,
        /// 该层配合约束。
        mates: Vec<MateId>,
    },
    /// 零件 occurrence 叶节点。
    Component {
        /// 组件实例 ID。
        id: ComponentId,
        /// 共享零件定义 ID。
        part_id: PartId,
        /// occurrence 名称。
        name: String,
    },
}

impl AssemblyNode {
    /// 获取节点 ID。
    pub fn node_id(&self) -> NodeId {
        match self {
            Self::Assembly { id, occurrence_id: None, .. } => NodeId::Assembly(*id),
            Self::Assembly { occurrence_id: Some(id), .. } => NodeId::AssemblyOccurrence(*id),
            Self::Component { id, .. } => NodeId::Component(*id),
        }
    }

    /// 获取显示名称。
    pub fn name(&self) -> &str {
        match self {
            Self::Assembly { name, .. } | Self::Component { name, .. } => name,
        }
    }

    /// 是否为装配体节点。
    pub fn is_assembly(&self) -> bool {
        matches!(self, Self::Assembly { .. })
    }

    /// 是否为组件 occurrence。
    pub fn is_component(&self) -> bool {
        matches!(self, Self::Component { .. })
    }
}

/// 树索引中的节点身份。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NodeId {
    /// 装配定义节点。
    Assembly(AssemblyId),
    /// 组件 occurrence 节点。
    Component(ComponentId),
    /// 子装配 occurrence 节点。
    AssemblyOccurrence(ComponentId),
}

/// 从根到目标节点的子索引路径。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TreePath {
    /// 子索引序列；空序列表示根。
    pub indices: Vec<usize>,
}

impl TreePath {
    /// 创建根路径。
    pub fn root() -> Self {
        Self { indices: Vec::new() }
    }

    /// 创建子路径。
    pub fn child(&self, index: usize) -> Self {
        let mut indices = self.indices.clone();
        indices.push(index);
        Self { indices }
    }

    /// 返回父路径。
    pub fn parent(&self) -> Option<Self> {
        let mut indices = self.indices.clone();
        indices.pop()?;
        Some(Self { indices })
    }

    /// 是否为根路径。
    pub fn is_root(&self) -> bool {
        self.indices.is_empty()
    }

    /// 返回路径深度。
    pub fn depth(&self) -> usize {
        self.indices.len()
    }

    /// 是否为另一路径的严格祖先。
    pub fn is_ancestor_of(&self, other: &TreePath) -> bool {
        self.indices.len() < other.indices.len()
            && self.indices.iter().zip(&other.indices).all(|(left, right)| left == right)
    }
}

/// 装配树操作错误。
#[derive(Debug, Clone)]
pub enum TreeError {
    /// 路径无效。
    InvalidPath,
    /// 根节点不可移除。
    CannotRemoveRoot,
    /// 组件叶节点不能拥有子节点。
    CannotAddChildToComponent,
    /// 配合只能登记到装配节点。
    CannotAddMateToComponent,
}
