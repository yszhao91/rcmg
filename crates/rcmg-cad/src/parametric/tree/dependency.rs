//! 特征关系的唯一作者；排序借用原邻接并复用公共内核。
use crate::parametric::{FeatureError, FeatureId};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};
use rcmg_core::directed_graph::topological_order;

/// 依赖图（有向无环图）
#[derive(Debug)]
pub struct DependencyGraph {
    /// 邻接表（特征 -> 依赖它的特征列表）
    dependents: BTreeMap<FeatureId, Vec<FeatureId>>,
}

impl DependencyGraph {
    /// 创建新的依赖图
    pub fn new() -> Self {
        Self {
            dependents: BTreeMap::new(),
        }
    }

    /// 添加依赖关系（feature 依赖 dependency）
    pub fn add_dependency(&mut self, feature: FeatureId, dependency: FeatureId) {
        self.dependents.entry(dependency).or_default().push(feature);
    }

    /// 移除特征的所有依赖关系
    pub fn remove_feature(&mut self, feature: FeatureId) {
        self.dependents.remove(&feature);
        for dependents in self.dependents.values_mut() {
            dependents.retain(|&id| id != feature);
        }
    }

    /// 获取依赖某个特征的所有特征（直接依赖）
    pub fn get_dependents(&self, feature: FeatureId) -> Vec<FeatureId> {
        self.dependents.get(&feature).cloned().unwrap_or_default()
    }

    /// 获取所有受影响的特征（递归依赖）
    pub fn get_affected_features(&self, feature: FeatureId) -> Vec<FeatureId> {
        let mut affected = Vec::new();
        let mut stack = vec![feature];
        let mut visited = alloc::collections::BTreeSet::new();

        while let Some(id) = stack.pop() {
            if visited.contains(&id) {
                continue;
            }
            visited.insert(id);

            if id != feature {
                affected.push(id);
            }

            if let Some(dependents) = self.dependents.get(&id) {
                for &dep in dependents {
                    if !visited.contains(&dep) {
                        stack.push(dep);
                    }
                }
            }
        }

        affected
    }

    /// 只排序选定子图，保持原LIFO及邻接插入顺序。
    pub fn topological_sort(&self, features: &[FeatureId]) -> Result<Vec<FeatureId>, FeatureError> {
        let selected: BTreeSet<_> = features.iter().copied().collect();
        // 原公开协议对重复选集也返回CircularDependency，不静默接受重复身份。
        if selected.len() != features.len() {
            return Err(FeatureError::CircularDependency);
        }
        let result = topological_order(
            selected.iter().copied(),
            |node| {
                self.dependents
                    .get(node)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|target| selected.contains(target))
            },
            Vec::new(),
        )
        .map_err(|_| FeatureError::CircularDependency)?;
        if result.complete {
            Ok(result.order)
        } else {
            Err(FeatureError::CircularDependency)
        }
    }
}

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}
