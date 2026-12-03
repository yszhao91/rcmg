use alloc::{collections::BTreeMap, string::String, vec::Vec};

use super::{
    super::AssemblyId,
    types::{AssemblyNode, NodeId, TreeError, TreePath},
};

/// 装配层级的树形兼容视图。
#[derive(Debug, Clone)]
pub struct AssemblyTree {
    /// 根装配节点。
    pub root: AssemblyNode,
    pub(super) node_index: BTreeMap<NodeId, Vec<TreePath>>,
}

impl AssemblyTree {
    /// 创建新装配树。
    pub fn new(root_assembly_id: AssemblyId, name: impl Into<String>) -> Self {
        let root = AssemblyNode::Assembly {
            id: root_assembly_id,
            occurrence_id: None,
            name: name.into(),
            children: Vec::new(),
            mates: Vec::new(),
        };
        let mut tree = Self { root, node_index: BTreeMap::new() };
        tree.rebuild_node_index();
        tree
    }

    /// 按稳定节点身份查找当前路径。
    pub fn find_node(&self, node_id: NodeId) -> Option<&TreePath> {
        self.node_index.get(&node_id).and_then(|paths| paths.first())
    }

    /// 返回共享定义展开后同一节点身份的全部路径。
    pub fn find_nodes(&self, node_id: NodeId) -> &[TreePath] {
        self.node_index.get(&node_id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// 按路径读取节点。
    pub fn get_node(&self, path: &TreePath) -> Result<&AssemblyNode, TreeError> {
        let mut current = &self.root;
        for &index in &path.indices {
            current = match current {
                AssemblyNode::Assembly { children, .. } => {
                    children.get(index).ok_or(TreeError::InvalidPath)?
                }
                AssemblyNode::Component { .. } => return Err(TreeError::InvalidPath),
            };
        }
        Ok(current)
    }

    /// 按路径可变读取节点。
    pub fn get_node_mut(&mut self, path: &TreePath) -> Result<&mut AssemblyNode, TreeError> {
        let mut current = &mut self.root;
        for &index in &path.indices {
            current = match current {
                AssemblyNode::Assembly { children, .. } => {
                    children.get_mut(index).ok_or(TreeError::InvalidPath)?
                }
                AssemblyNode::Component { .. } => return Err(TreeError::InvalidPath),
            };
        }
        Ok(current)
    }

    pub(in crate::assembly) fn rebuild_node_index(&mut self) {
        let mut index = BTreeMap::<NodeId, Vec<TreePath>>::new();
        index_node(&self.root, &TreePath::root(), &mut index);
        self.node_index = index;
    }
}

fn index_node(
    node: &AssemblyNode,
    path: &TreePath,
    index: &mut BTreeMap<NodeId, Vec<TreePath>>,
) {
    index.entry(node.node_id()).or_default().push(path.clone());
    if let AssemblyNode::Assembly { children, .. } = node {
        for (position, child) in children.iter().enumerate() {
            index_node(child, &path.child(position), index);
        }
    }
}
