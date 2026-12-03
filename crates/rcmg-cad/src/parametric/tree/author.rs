//! 特征树作者、状态失效及公开查询；不承载排序或计算算法。
use super::DependencyGraph;
use crate::parametric::{Feature, FeatureId, FeatureNode};
use alloc::{boxed::Box, collections::BTreeMap, vec::Vec};

/// 特征树
pub struct FeatureTree {
    /// 所有特征节点
    pub(super) nodes: BTreeMap<FeatureId, FeatureNode>,
    /// 依赖图
    pub(super) dependency_graph: DependencyGraph,
    /// 下一个特征 ID
    next_id: u64,
}

impl FeatureTree {
    /// 创建新的特征树
    pub fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
            dependency_graph: DependencyGraph::new(),
            next_id: 1,
        }
    }

    /// 添加特征
    pub fn add_feature(&mut self, feature: Box<dyn Feature>) -> FeatureId {
        let id = FeatureId::new(self.next_id);
        self.next_id += 1;

        // 添加依赖关系
        let dependencies = feature.dependencies();
        for dep in dependencies {
            self.dependency_graph.add_dependency(id, dep);
        }

        // 创建节点
        let node = FeatureNode::new(id, feature);
        self.nodes.insert(id, node);

        id
    }

    /// 获取特征节点
    pub fn get_node(&self, id: FeatureId) -> Option<&FeatureNode> {
        self.nodes.get(&id)
    }

    /// 获取可变特征节点
    pub fn get_node_mut(&mut self, id: FeatureId) -> Option<&mut FeatureNode> {
        self.nodes.get_mut(&id)
    }

    /// 删除特征
    pub fn remove_feature(&mut self, id: FeatureId) -> bool {
        if self.nodes.remove(&id).is_some() {
            self.dependency_graph.remove_feature(id);
            // 标记所有依赖此特征的特征为无效
            let affected = self.dependency_graph.get_affected_features(id);
            for affected_id in affected {
                if let Some(node) = self.nodes.get_mut(&affected_id) {
                    node.invalidate();
                }
            }
            true
        } else {
            false
        }
    }

    /// 标记特征为无效（需要重新计算）
    pub fn invalidate_feature(&mut self, id: FeatureId) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.invalidate();
        }

        // 标记所有依赖此特征的特征为无效
        let affected = self.dependency_graph.get_affected_features(id);
        for affected_id in affected {
            if let Some(node) = self.nodes.get_mut(&affected_id) {
                node.invalidate();
            }
        }
    }

    /// 抑制特征
    pub fn suppress_feature(&mut self, id: FeatureId) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.suppress();
        }
        self.invalidate_dependents(id);
    }

    /// 取消抑制特征
    pub fn unsuppress_feature(&mut self, id: FeatureId) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.unsuppress();
        }
        self.invalidate_dependents(id);
    }

    /// 标记依赖某个特征的所有特征为无效
    fn invalidate_dependents(&mut self, id: FeatureId) {
        let affected = self.dependency_graph.get_affected_features(id);
        for affected_id in affected {
            if let Some(node) = self.nodes.get_mut(&affected_id) {
                node.invalidate();
            }
        }
    }

    /// 获取所有特征 ID
    pub fn all_features(&self) -> Vec<FeatureId> {
        self.nodes.keys().copied().collect()
    }

    /// 获取特征数量
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// 是否为空
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// 获取所有节点的迭代器
    pub fn nodes(&self) -> impl Iterator<Item = (&FeatureId, &FeatureNode)> {
        self.nodes.iter()
    }

    /// 获取依赖图的迭代器（返回每个特征及其依赖的特征列表）
    pub fn dependencies(&self) -> impl Iterator<Item = (FeatureId, Vec<FeatureId>)> + '_ {
        self.nodes.keys().map(move |&feature_id| {
            let deps = self.dependency_graph.get_dependents(feature_id);
            (feature_id, deps)
        })
    }
}

impl Default for FeatureTree {
    fn default() -> Self {
        Self::new()
    }
}
