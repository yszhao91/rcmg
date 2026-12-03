//! 原作者树的重算事务，顺序统一由依赖适配器提供。
use super::FeatureTree;
use crate::parametric::{FeatureContext, FeatureError, FeatureId, FeatureResult, FeatureState};
use alloc::{vec, vec::Vec};

impl FeatureTree {
    /// 重新计算特征
    pub fn recompute_feature(
        &mut self,
        id: FeatureId,
        params: &crate::parametric::parameter::ParameterTable,
    ) -> Result<(), FeatureError> {
        // 获取需要计算的特征列表（拓扑排序）
        let mut to_compute = vec![id];
        to_compute.extend(self.dependency_graph.get_affected_features(id));

        let sorted = self.dependency_graph.topological_sort(&to_compute)?;

        // 按顺序计算
        for feature_id in sorted {
            self.compute_single_feature(feature_id, params)?;
        }

        Ok(())
    }

    /// 重新计算所有无效特征
    pub fn recompute_all(
        &mut self,
        params: &crate::parametric::parameter::ParameterTable,
    ) -> Result<(), FeatureError> {
        let invalid_features: Vec<FeatureId> = self
            .nodes
            .iter()
            .filter(|(_, node)| node.needs_recompute())
            .map(|(&id, _)| id)
            .collect();

        if invalid_features.is_empty() {
            return Ok(());
        }

        let sorted = self.dependency_graph.topological_sort(&invalid_features)?;

        for feature_id in sorted {
            self.compute_single_feature(feature_id, params)?;
        }

        Ok(())
    }

    /// 计算单个特征
    fn compute_single_feature(
        &mut self,
        id: FeatureId,
        params: &crate::parametric::parameter::ParameterTable,
    ) -> Result<(), FeatureError> {
        // 获取依赖特征的结果
        let dependencies = {
            let node = self
                .nodes
                .get(&id)
                .ok_or(FeatureError::MissingDependency(id))?;
            node.feature.dependencies()
        };

        let mut dep_results = Vec::new();
        for dep_id in dependencies {
            let dep_node = self
                .nodes
                .get(&dep_id)
                .ok_or(FeatureError::MissingDependency(dep_id))?;

            if dep_node.state == FeatureState::Suppressed {
                // 依赖被抑制，使用空结果
                dep_results.push((dep_id, FeatureResult::empty()));
            } else if let Some(result) = &dep_node.result {
                dep_results.push((dep_id, result.clone()));
            } else {
                return Err(FeatureError::MissingDependency(dep_id));
            }
        }

        // 计算特征
        let context = FeatureContext {
            dependencies: &dep_results,
            parameters: params,
        };

        let node = self
            .nodes
            .get_mut(&id)
            .ok_or(FeatureError::MissingDependency(id))?;

        if node.state == FeatureState::Suppressed {
            return Ok(());
        }

        match node.feature.compute(&context) {
            Ok(result) => {
                node.result = Some(result);
                node.state = FeatureState::Valid;
                node.error = None;
                Ok(())
            }
            Err(err) => {
                node.state = FeatureState::Error;
                node.error = Some(err.clone());
                Err(err)
            }
        }
    }
}
