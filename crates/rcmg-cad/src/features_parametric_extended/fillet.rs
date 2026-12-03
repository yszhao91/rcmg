//! 参数化网格圆角特征。

use alloc::{boxed::Box, string::String, vec, vec::Vec};

use crate::features_parametric::ParametricValue;
use crate::mesh_blend::MeshBlendProfile;
use crate::parametric::{Feature, FeatureContext, FeatureError, FeatureId, FeatureResult, ParameterId};

use super::shared::{apply_edge_transition, dependency};

/// 由稳定网格边索引和参数半径驱动的圆角特征。
#[derive(Clone)]
pub struct FilletFeature {
    name: String,
    base_feature: FeatureId,
    edge_indices: Vec<usize>,
    radius: ParametricValue,
    segments: usize,
    tolerance: f32,
}

impl FilletFeature {
    /// 创建恒定半径圆角特征。
    pub fn new(name: String, base_feature: FeatureId, edge_indices: Vec<usize>, radius: f32) -> Self {
        Self { name, base_feature, edge_indices, radius: ParametricValue::Constant(radius), segments: 8, tolerance: 1.0e-5 }
    }
    /// 创建参数驱动圆角特征。
    pub fn with_parameter(name: String, base_feature: FeatureId, edge_indices: Vec<usize>, parameter: ParameterId) -> Self {
        Self { name, base_feature, edge_indices, radius: ParametricValue::Parameter(parameter), segments: 8, tolerance: 1.0e-5 }
    }
    /// 设置横向圆弧离散段数。
    pub fn with_segments(mut self, segments: usize) -> Self { self.segments = segments; self }
    /// 设置网格拓扑和退化判断容差。
    pub fn with_tolerance(mut self, tolerance: f32) -> Self { self.tolerance = tolerance; self }
}

impl Feature for FilletFeature {
    fn name(&self) -> &str { &self.name }
    fn feature_type(&self) -> &str { "Fillet" }
    fn dependencies(&self) -> Vec<FeatureId> { vec![self.base_feature] }
    fn compute(&self, context: &FeatureContext) -> Result<FeatureResult, FeatureError> {
        self.validate()?;
        let radius = self.radius.get_value(context.parameters)?;
        if !radius.is_finite() || radius <= 0.0 {
            return Err(FeatureError::InvalidParameter("圆角半径必须是正有限值".into()));
        }
        apply_edge_transition(
            dependency(context, self.base_feature)?,
            &self.edge_indices,
            MeshBlendProfile::Fillet { radius, segments: self.segments },
            self.tolerance,
        )
    }
    fn validate(&self) -> Result<(), FeatureError> {
        if self.edge_indices.is_empty() || !(2..=128).contains(&self.segments) || !self.tolerance.is_finite() || self.tolerance <= 0.0 {
            return Err(FeatureError::InvalidParameter("圆角边、离散段数或容差无效".into()));
        }
        Ok(())
    }
    fn clone_feature(&self) -> Box<dyn Feature> { Box::new(self.clone()) }
}
