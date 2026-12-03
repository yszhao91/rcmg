//! 参数化拉伸特征。

use alloc::{boxed::Box, collections::BTreeMap, string::{String, ToString}, vec::Vec};
use rcmg_core::XYZ;

use crate::features::{Profile, try_extrude};
use crate::parametric::{Expression, Feature, FeatureContext, FeatureError, FeatureId, FeatureResult, ParameterId};
use super::ParametricValue;

/// 参数驱动的闭合轮廓拉伸。
#[derive(Clone)]
pub struct ExtrudeFeature { name: String, profile_points: Vec<XYZ<f32>>, distance: ParametricValue }

impl ExtrudeFeature {
    /// 创建恒定距离拉伸。
    pub fn new(name: String, profile_points: Vec<XYZ<f32>>, distance: f32) -> Self { Self { name, profile_points, distance: ParametricValue::Constant(distance) } }
    /// 创建参数驱动拉伸。
    pub fn with_parameter(name: String, profile_points: Vec<XYZ<f32>>, parameter: ParameterId) -> Self { Self { name, profile_points, distance: ParametricValue::Parameter(parameter) } }
    /// 创建表达式驱动拉伸。
    pub fn with_expression(name: String, profile_points: Vec<XYZ<f32>>, expression: Expression) -> Self { Self { name, profile_points, distance: ParametricValue::Expression(expression) } }
}

impl Feature for ExtrudeFeature {
    fn name(&self) -> &str { &self.name }
    fn feature_type(&self) -> &str { "Extrude" }
    fn dependencies(&self) -> Vec<FeatureId> { Vec::new() }
    fn compute(&self, context: &FeatureContext) -> Result<FeatureResult, FeatureError> {
        self.validate()?;
        let distance = self.distance.get_value(context.parameters)?;
        let result = try_extrude(&Profile::new(self.profile_points.clone()), distance)
            .map_err(|error| FeatureError::GeometryError(error.to_string()))?;
        Ok(FeatureResult::new(result.vertices, result.indices))
    }
    fn validate(&self) -> Result<(), FeatureError> {
        if self.profile_points.len() < 3 { return Err(FeatureError::InvalidParameter("拉伸轮廓至少需要三个点".into())); }
        Ok(())
    }
    fn clone_feature(&self) -> Box<dyn Feature> { Box::new(self.clone()) }
    fn serialize_parameters(&self) -> BTreeMap<String, String> {
        let mut output = BTreeMap::new();
        output.insert("distance".to_string(), scalar_source(&self.distance));
        output
    }
}

fn scalar_source(value: &ParametricValue) -> String {
    match value {
        ParametricValue::Constant(value) => alloc::format!("{}", value),
        ParametricValue::Parameter(id) => alloc::format!("param_{}", id.0),
        ParametricValue::Expression(_) => "expression".to_string(),
    }
}
