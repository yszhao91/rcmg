//! 参数化网格倒角特征。

use alloc::{boxed::Box, string::String, vec, vec::Vec};

use crate::features_parametric::ParametricValue;
use crate::mesh_blend::MeshBlendProfile;
use crate::parametric::{Feature, FeatureContext, FeatureError, FeatureId, FeatureResult, ParameterId};

use super::shared::{apply_edge_transition, dependency};

/// 由稳定网格边索引和双侧距离驱动的倒角特征。
#[derive(Clone)]
pub struct ChamferFeature {
    name: String,
    base_feature: FeatureId,
    edge_indices: Vec<usize>,
    distance_a: ParametricValue,
    distance_b: ParametricValue,
    tolerance: f32,
}

impl ChamferFeature {
    /// 创建对称倒角特征。
    pub fn new(name: String, base_feature: FeatureId, edge_indices: Vec<usize>, distance: f32) -> Self {
        Self { name, base_feature, edge_indices, distance_a: ParametricValue::Constant(distance), distance_b: ParametricValue::Constant(distance), tolerance: 1.0e-5 }
    }
    /// 创建由同一参数驱动两侧距离的倒角特征。
    pub fn with_parameter(name: String, base_feature: FeatureId, edge_indices: Vec<usize>, parameter: ParameterId) -> Self {
        Self { name, base_feature, edge_indices, distance_a: ParametricValue::Parameter(parameter), distance_b: ParametricValue::Parameter(parameter), tolerance: 1.0e-5 }
    }
    /// 设置独立双侧距离。
    pub fn with_distances(mut self, first: ParametricValue, second: ParametricValue) -> Self {
        self.distance_a = first; self.distance_b = second; self
    }
    /// 设置网格拓扑和退化判断容差。
    pub fn with_tolerance(mut self, tolerance: f32) -> Self { self.tolerance = tolerance; self }
}

impl Feature for ChamferFeature {
    fn name(&self) -> &str { &self.name }
    fn feature_type(&self) -> &str { "Chamfer" }
    fn dependencies(&self) -> Vec<FeatureId> { vec![self.base_feature] }
    fn compute(&self, context: &FeatureContext) -> Result<FeatureResult, FeatureError> {
        self.validate()?;
        let distance_a = self.distance_a.get_value(context.parameters)?;
        let distance_b = self.distance_b.get_value(context.parameters)?;
        if !distance_a.is_finite() || distance_a <= 0.0 || !distance_b.is_finite() || distance_b <= 0.0 {
            return Err(FeatureError::InvalidParameter("倒角双侧距离必须是正有限值".into()));
        }
        apply_edge_transition(
            dependency(context, self.base_feature)?,
            &self.edge_indices,
            MeshBlendProfile::Chamfer { distance_a, distance_b },
            self.tolerance,
        )
    }
    fn validate(&self) -> Result<(), FeatureError> {
        if self.edge_indices.is_empty() || !self.tolerance.is_finite() || self.tolerance <= 0.0 {
            return Err(FeatureError::InvalidParameter("倒角边选择或容差无效".into()));
        }
        Ok(())
    }
    fn clone_feature(&self) -> Box<dyn Feature> { Box::new(self.clone()) }
}
