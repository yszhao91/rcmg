//! 参数化任意轴旋转特征。

use alloc::{boxed::Box, collections::BTreeMap, string::{String, ToString}, vec::Vec};
use rcmg_core::XYZ;

use crate::features::{Profile, RevolveParams, try_revolve};
use crate::parametric::{Expression, Feature, FeatureContext, FeatureError, FeatureId, FeatureResult, ParameterId};
use super::ParametricValue;

/// 参数驱动的任意轴旋转曲面特征。
#[derive(Clone)]
pub struct RevolveFeature {
    name: String,
    profile_points: Vec<XYZ<f32>>,
    axis_origin: XYZ<f32>,
    axis_direction: XYZ<f32>,
    angle: ParametricValue,
    segments: usize,
}

impl RevolveFeature {
    /// 创建恒定角度旋转。
    pub fn new(name: String, profile_points: Vec<XYZ<f32>>, axis_origin: XYZ<f32>, axis_direction: XYZ<f32>, angle: f32) -> Self {
        Self { name, profile_points, axis_origin, axis_direction, angle: ParametricValue::Constant(angle), segments: 32 }
    }
    /// 创建参数驱动旋转。
    pub fn with_parameter(name: String, profile_points: Vec<XYZ<f32>>, axis_origin: XYZ<f32>, axis_direction: XYZ<f32>, parameter: ParameterId) -> Self {
        Self { name, profile_points, axis_origin, axis_direction, angle: ParametricValue::Parameter(parameter), segments: 32 }
    }
    /// 创建表达式驱动旋转。
    pub fn with_expression(name: String, profile_points: Vec<XYZ<f32>>, axis_origin: XYZ<f32>, axis_direction: XYZ<f32>, expression: Expression) -> Self {
        Self { name, profile_points, axis_origin, axis_direction, angle: ParametricValue::Expression(expression), segments: 32 }
    }
    /// 设置环向离散段数。
    pub fn with_segments(mut self, segments: usize) -> Self { self.segments = segments; self }
}

impl Feature for RevolveFeature {
    fn name(&self) -> &str { &self.name }
    fn feature_type(&self) -> &str { "Revolve" }
    fn dependencies(&self) -> Vec<FeatureId> { Vec::new() }
    fn compute(&self, context: &FeatureContext) -> Result<FeatureResult, FeatureError> {
        self.validate()?;
        let result = try_revolve(RevolveParams {
            profile: Profile::new(self.profile_points.clone()),
            axis_origin: self.axis_origin,
            axis_direction: self.axis_direction,
            angle: self.angle.get_value(context.parameters)?,
            segments: self.segments,
            close_profile: false,
        }).map_err(|error| FeatureError::GeometryError(error.to_string()))?;
        Ok(FeatureResult::new(result.vertices, result.indices))
    }
    fn validate(&self) -> Result<(), FeatureError> {
        if self.profile_points.len() < 2 || self.segments == 0 { return Err(FeatureError::InvalidParameter("旋转轮廓或离散段数无效".into())); }
        Ok(())
    }
    fn clone_feature(&self) -> Box<dyn Feature> { Box::new(self.clone()) }
    fn serialize_parameters(&self) -> BTreeMap<String, String> {
        let mut output = BTreeMap::new();
        output.insert("angle".to_string(), match &self.angle {
            ParametricValue::Constant(value) => alloc::format!("{}", value),
            ParametricValue::Parameter(id) => alloc::format!("param_{}", id.0),
            ParametricValue::Expression(_) => "expression".to_string(),
        });
        for (name, value) in [
            ("axis_origin_x", self.axis_origin.x), ("axis_origin_y", self.axis_origin.y), ("axis_origin_z", self.axis_origin.z),
            ("axis_direction_x", self.axis_direction.x), ("axis_direction_y", self.axis_direction.y), ("axis_direction_z", self.axis_direction.z),
        ] { output.insert(name.to_string(), alloc::format!("{}", value)); }
        output
    }
}
