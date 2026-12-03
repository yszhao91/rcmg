//! 原特征树消费者合同，保持历史验证内容。
use super::*;
use crate::parametric::{
    Feature, FeatureContext, FeatureError, FeatureId, FeatureResult, FeatureState,
};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

struct DummyFeature {
    name: String,
    deps: Vec<FeatureId>,
}

impl Feature for DummyFeature {
    fn name(&self) -> &str {
        &self.name
    }

    fn feature_type(&self) -> &str {
        "Dummy"
    }

    fn dependencies(&self) -> Vec<FeatureId> {
        self.deps.clone()
    }

    fn compute(&self, _context: &FeatureContext) -> Result<FeatureResult, FeatureError> {
        Ok(FeatureResult::empty())
    }

    fn clone_feature(&self) -> Box<dyn Feature> {
        Box::new(DummyFeature {
            name: self.name.clone(),
            deps: self.deps.clone(),
        })
    }
}

#[test]
fn test_feature_tree_add() {
    let mut tree = FeatureTree::new();
    let id = tree.add_feature(Box::new(DummyFeature {
        name: "Test".into(),
        deps: Vec::new(),
    }));

    assert_eq!(tree.len(), 1);
    assert!(tree.get_node(id).is_some());
}

#[test]
fn test_feature_tree_remove() {
    let mut tree = FeatureTree::new();
    let id = tree.add_feature(Box::new(DummyFeature {
        name: "Test".into(),
        deps: Vec::new(),
    }));

    assert!(tree.remove_feature(id));
    assert_eq!(tree.len(), 0);
}

#[test]
fn test_dependency_graph() {
    let mut graph = DependencyGraph::new();
    let id1 = FeatureId(1);
    let id2 = FeatureId(2);
    let id3 = FeatureId(3);

    // id2 依赖 id1, id3 依赖 id2
    graph.add_dependency(id2, id1);
    graph.add_dependency(id3, id2);

    let dependents = graph.get_dependents(id1);
    assert_eq!(dependents, vec![id2]);

    let affected = graph.get_affected_features(id1);
    assert_eq!(affected.len(), 2);
    assert!(affected.contains(&id2));
    assert!(affected.contains(&id3));
}

#[test]
fn test_topological_sort() {
    let mut graph = DependencyGraph::new();
    let id1 = FeatureId(1);
    let id2 = FeatureId(2);
    let id3 = FeatureId(3);

    graph.add_dependency(id2, id1);
    graph.add_dependency(id3, id2);

    let sorted = graph.topological_sort(&[id1, id2, id3]).unwrap();

    // id1 应该在 id2 之前，id2 应该在 id3 之前
    let pos1 = sorted.iter().position(|&id| id == id1).unwrap();
    let pos2 = sorted.iter().position(|&id| id == id2).unwrap();
    let pos3 = sorted.iter().position(|&id| id == id3).unwrap();

    assert!(pos1 < pos2);
    assert!(pos2 < pos3);
}

#[test]
fn test_feature_tree_invalidation() {
    let mut tree = FeatureTree::new();
    let id1 = tree.add_feature(Box::new(DummyFeature {
        name: "Feature1".into(),
        deps: Vec::new(),
    }));
    let id2 = tree.add_feature(Box::new(DummyFeature {
        name: "Feature2".into(),
        deps: vec![id1],
    }));

    // 计算所有特征
    let params = crate::ParameterTable::new();
    tree.recompute_all(&params).unwrap();
    assert_eq!(tree.get_node(id1).unwrap().state, FeatureState::Valid);
    assert_eq!(tree.get_node(id2).unwrap().state, FeatureState::Valid);

    // 标记 id1 为无效
    tree.invalidate_feature(id1);
    assert_eq!(tree.get_node(id1).unwrap().state, FeatureState::Invalid);
    assert_eq!(tree.get_node(id2).unwrap().state, FeatureState::Invalid);
}
