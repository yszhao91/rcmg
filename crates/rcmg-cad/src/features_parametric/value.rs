//! 常量、参数和表达式统一求值。

use crate::parametric::{Expression, FeatureError, ParameterId, ParameterTable};

/// 可由常量、参数或表达式驱动的标量。
#[derive(Debug, Clone)]
pub enum ParametricValue {
    /// 常量。
    Constant(f32),
    /// 参数引用。
    Parameter(ParameterId),
    /// 表达式。
    Expression(Expression),
}

/// 旋转角度兼容别名。
pub type RevolveAngle = ParametricValue;

impl ParametricValue {
    /// 在参数表上下文中求值。
    pub fn get_value(&self, parameters: &ParameterTable) -> Result<f32, FeatureError> {
        match self {
            Self::Constant(value) => Ok(*value),
            Self::Parameter(id) => parameters.get(*id)
                .ok_or_else(|| FeatureError::InvalidParameter(alloc::format!("参数 {:?} 不存在", id)))?
                .value.as_f64().map(|value| value as f32)
                .ok_or_else(|| FeatureError::InvalidParameter("参数必须是数值".into())),
            Self::Expression(expression) => expression.evaluate(parameters).map(|value| value as f32)
                .map_err(|error| FeatureError::InvalidParameter(alloc::format!("表达式求值失败: {}", error))),
        }
    }

    /// 仅求常量值，非恒定定义返回 `0`，供缺少参数上下文的兼容装配调用使用。
    pub fn evaluate_simple(&self) -> f32 {
        match self { Self::Constant(value) => *value, _ => 0.0 }
    }
}
