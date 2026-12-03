use alloc::{collections::VecDeque, vec::Vec};

use super::{
    model::AssemblyTree,
    types::{AssemblyNode, TreePath},
};
use crate::assembly::{AssemblyId, ComponentId};

impl AssemblyTree {
    /// 深度优先遍历节点与当前路径。
    pub fn depth_first_traverse<F>(&self, mut visitor: F)
    where
        F: FnMut(&AssemblyNode, &TreePath),
    {
        dfs_recursive(&self.root, &TreePath::root(), &mut visitor);
    }

    /// 广度优先遍历节点与当前路径。
    pub fn breadth_first_traverse<F>(&self, mut visitor: F)
    where
        F: FnMut(&AssemblyNode, &TreePath),
    {
        let mut queue = VecDeque::new();
        queue.push_back((&self.root, TreePath::root()));
        while let Some((node, path)) = queue.pop_front() {
            visitor(node, &path);
            if let AssemblyNode::Assembly { children, .. } = node {
                for (index, child) in children.iter().enumerate() {
                    queue.push_back((child, path.child(index)));
                }
            }
        }
    }

    /// 返回全部组件 occurrence 和路径。
    pub fn get_all_components(&self) -> Vec<(ComponentId, TreePath)> {
        let mut result = Vec::new();
        self.depth_first_traverse(|node, path| {
            if let AssemblyNode::Component { id, .. } = node {
                result.push((*id, path.clone()));
            }
        });
        result
    }

    /// 返回全部装配节点和路径。
    pub fn get_all_assemblies(&self) -> Vec<(AssemblyId, TreePath)> {
        let mut result = Vec::new();
        self.depth_first_traverse(|node, path| {
            if let AssemblyNode::Assembly { id, .. } = node {
                result.push((*id, path.clone()));
            }
        });
        result
    }
}

fn dfs_recursive<F>(node: &AssemblyNode, path: &TreePath, visitor: &mut F)
where
    F: FnMut(&AssemblyNode, &TreePath),
{
    visitor(node, path);
    if let AssemblyNode::Assembly { children, .. } = node {
        for (index, child) in children.iter().enumerate() {
            dfs_recursive(child, &path.child(index), visitor);
        }
    }
}
