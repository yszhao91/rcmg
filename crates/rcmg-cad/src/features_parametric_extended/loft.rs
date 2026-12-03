//! 参数化放样特征。

use alloc::{boxed::Box, string::{String, ToString}, vec::Vec};

use crate::features::Profile;
use crate::loft::{LoftParams, loft};
use crate::parametric::{Feature, FeatureContext, FeatureError, FeatureId, FeatureResult};

/// 在多个同拓扑闭合轮廓之间生成三角条带的放样特征。
#[derive(Clone)]
pub struct LoftFeature {
    name: String,
    profiles: Vec<Profile>,
    closed: bool,
}

impl LoftFeature {
    /// 创建放样特征。
    pub fn new(name: String, profiles: Vec<Profile>, closed: bool) -> Self { Self { name, profiles, closed } }
    fn compute_loft(&self) -> Result<FeatureResult, FeatureError> {
        self.validate()?;
        let result = loft::<f32>(LoftParams { profiles: self.profiles.clone(), closed: self.closed })
            .map_err(|error| FeatureError::GeometryError(error.to_string()))?;
        Ok(FeatureResult::new(result.vertices, result.indices))
    }
}

impl Feature for LoftFeature {
    fn name(&self) -> &str { &self.name }
    fn feature_type(&self) -> &str { "Loft" }
    fn dependencies(&self) -> Vec<FeatureId> { Vec::new() }
    fn compute(&self, _context: &FeatureContext) -> Result<FeatureResult, FeatureError> { self.compute_loft() }
    fn validate(&self) -> Result<(), FeatureError> {
        if self.profiles.len() < 2 || self.profiles.iter().any(|profile| profile.points.len() < 3) {
            return Err(FeatureError::InvalidParameter("放样至少需要两个有效闭合轮廓".into()));
        }
        Ok(())
    }
    fn clone_feature(&self) -> Box<dyn Feature> { Box::new(self.clone()) }
}
