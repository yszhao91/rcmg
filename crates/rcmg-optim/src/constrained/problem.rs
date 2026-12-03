//! 约束问题评估契约。

use alloc::vec::Vec;
use rcmg_linalg::DenseMatrix;

/// 用户问题评估错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstrainedEvaluationError {
    /// 用户模型无法在当前点求值。
    EvaluationFailed,
    /// 梯度、约束或 Jacobian 维数不一致。
    DimensionMismatch,
    /// 评估结果包含 NaN 或无穷值。
    NonFiniteOutput,
}

impl core::fmt::Display for ConstrainedEvaluationError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EvaluationFailed => write!(formatter, "约束问题在当前变量处无法求值"),
            Self::DimensionMismatch => write!(formatter, "约束问题评估维数不一致"),
            Self::NonFiniteOutput => write!(formatter, "约束问题评估包含非有限值"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ConstrainedEvaluationError {}

/// 一次完整目标与约束评估。
#[derive(Debug, Clone, PartialEq)]
pub struct ConstrainedEvaluation {
    objective: f64,
    objective_gradient: Vec<f64>,
    equality_values: Vec<f64>,
    equality_jacobian: DenseMatrix,
    inequality_values: Vec<f64>,
    inequality_jacobian: DenseMatrix,
}

impl ConstrainedEvaluation {
    /// 从目标、梯度、约束和 Jacobian 构造并验证评估。
    pub fn new(
        objective: f64,
        objective_gradient: Vec<f64>,
        equality_values: Vec<f64>,
        equality_jacobian: DenseMatrix,
        inequality_values: Vec<f64>,
        inequality_jacobian: DenseMatrix,
    ) -> Result<Self, ConstrainedEvaluationError> {
        let variables = objective_gradient.len();
        if equality_jacobian.rows() != equality_values.len()
            || equality_jacobian.columns() != variables
            || inequality_jacobian.rows() != inequality_values.len()
            || inequality_jacobian.columns() != variables
        {
            return Err(ConstrainedEvaluationError::DimensionMismatch);
        }
        if !objective.is_finite()
            || objective_gradient
                .iter()
                .chain(&equality_values)
                .chain(&inequality_values)
                .any(|value| !value.is_finite())
        {
            return Err(ConstrainedEvaluationError::NonFiniteOutput);
        }
        Ok(Self {
            objective,
            objective_gradient,
            equality_values,
            equality_jacobian,
            inequality_values,
            inequality_jacobian,
        })
    }

    /// 目标值。
    pub fn objective(&self) -> f64 {
        self.objective
    }
    /// 目标梯度。
    pub fn objective_gradient(&self) -> &[f64] {
        &self.objective_gradient
    }
    /// 等式约束值。
    pub fn equality_values(&self) -> &[f64] {
        &self.equality_values
    }
    /// 等式约束 Jacobian。
    pub fn equality_jacobian(&self) -> &DenseMatrix {
        &self.equality_jacobian
    }
    /// 不等式约束值，满足时小于等于零。
    pub fn inequality_values(&self) -> &[f64] {
        &self.inequality_values
    }
    /// 不等式约束 Jacobian。
    pub fn inequality_jacobian(&self) -> &DenseMatrix {
        &self.inequality_jacobian
    }
}

/// 可微非线性约束问题。
pub trait ConstrainedProblem {
    /// 优化变量维数。
    fn variable_count(&self) -> usize;
    /// 在指定变量处同时计算目标、梯度、约束和 Jacobian。
    fn evaluate(
        &self,
        variables: &[f64],
    ) -> Result<ConstrainedEvaluation, ConstrainedEvaluationError>;
}
