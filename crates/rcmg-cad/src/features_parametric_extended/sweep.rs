//! 参数化扫掠特征。

use alloc::{boxed::Box, string::{String, ToString}, vec::Vec};
use rcmg_core::XYZ;
use crate::features::Profile;
use crate::features_parametric::ParametricValue;
use crate::parametric::{Feature, FeatureContext, FeatureError, FeatureId, FeatureResult, ParameterTable};
use crate::sweep::{SweepParams, sweep};

/// 沿离散路径放置轮廓并支持缩放和扭转的扫掠特征。
#[derive(Clone)]
pub struct SweepFeature {
    name: String,
    profile: Profile,
    path_points: Vec<XYZ<f32>>,
    twist: Option<ParametricValue>,
    scale_start: ParametricValue,
    scale_end: ParametricValue,
}

impl SweepFeature {
    /// 创建扫掠特征。
    pub fn new(name: String, profile: Profile, path_points: Vec<XYZ<f32>>) -> Self {
        Self { name, profile, path_points, twist: None, scale_start: ParametricValue::Constant(1.0), scale_end: ParametricValue::Constant(1.0) }
    }
    /// 设置沿路径累计扭转角。
    pub fn with_twist(mut self, twist: ParametricValue) -> Self { self.twist = Some(twist); self }
    /// 设置起止轮廓缩放。
    pub fn with_scale(mut self, start: ParametricValue, end: ParametricValue) -> Self { self.scale_start = start; self.scale_end = end; self }

    fn compute_sweep(&self, parameters: &ParameterTable) -> Result<FeatureResult, FeatureError> {
        self.validate()?;
        let scale_start = self.scale_start.get_value(parameters)?;
        let scale_end = self.scale_end.get_value(parameters)?;
        let twist = self.twist.as_ref().map(|value| value.get_value(parameters)).transpose()?.unwrap_or(0.0);
        if !scale_start.is_finite() || scale_start <= 0.0 || !scale_end.is_finite() || scale_end <= 0.0 || !twist.is_finite() {
            return Err(FeatureError::InvalidParameter("扫掠缩放或扭转参数无效".into()));
        }
        let result = sweep(SweepParams {
            profile: self.profile.clone(),
            path_points: self.path_points.clone(),
            twist: Some(twist),
            scale_start,
            scale_end,
        })
        .map_err(|error| FeatureError::GeometryError(error.to_string()))?;
        Ok(FeatureResult::new(result.vertices, result.indices))
    }
}

impl Feature for SweepFeature {
    fn name(&self) -> &str { &self.name }
    fn feature_type(&self) -> &str { "Sweep" }
    fn dependencies(&self) -> Vec<FeatureId> { Vec::new() }
    fn compute(&self, context: &FeatureContext) -> Result<FeatureResult, FeatureError> { self.compute_sweep(context.parameters) }
    fn validate(&self) -> Result<(), FeatureError> {
        if self.path_points.len() < 2 || self.profile.points.len() < 3 {
            return Err(FeatureError::InvalidParameter("扫掠至少需要两个路径点和三个轮廓点".into()));
        }
        if self.path_points.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(FeatureError::InvalidParameter("扫掠路径包含重复相邻点".into()));
        }
        Ok(())
    }
    fn clone_feature(&self) -> Box<dyn Feature> { Box::new(self.clone()) }
}
