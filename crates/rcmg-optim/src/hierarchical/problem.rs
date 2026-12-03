//! 分层问题与单级评估契约。

use alloc::vec::Vec;
use rcmg_linalg::DenseMatrix;

/// 单级残差评估构造错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HierarchicalEvaluationError {
    /// 残差数量与 Jacobian 行数不同。
    DimensionMismatch,
    /// 评估包含 NaN 或无穷值。
    NonFiniteOutput,
}

impl core::fmt::Display for HierarchicalEvaluationError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::DimensionMismatch => formatter.write_str("分层残差与 Jacobian 维数不一致"),
            Self::NonFiniteOutput => formatter.write_str("分层残差评估包含非有限值"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for HierarchicalEvaluationError {}

/// 一个优先级的残差与 Jacobian。
#[derive(Debug, Clone, PartialEq)]
pub struct HierarchicalEvaluation {
    residuals: Vec<f64>,
    jacobian: DenseMatrix,
}

impl HierarchicalEvaluation {
    /// 构造经过维数和有限性验证的单级评估。
    pub fn new(
        residuals: Vec<f64>,
        jacobian: DenseMatrix,
    ) -> Result<Self, HierarchicalEvaluationError> {
        if jacobian.rows() != residuals.len() {
            return Err(HierarchicalEvaluationError::DimensionMismatch);
        }
        if residuals.iter().any(|value| !value.is_finite()) {
            return Err(HierarchicalEvaluationError::NonFiniteOutput);
        }
        Ok(Self {
            residuals,
            jacobian,
        })
    }

    /// 当前级别的残差。
    pub fn residuals(&self) -> &[f64] {
        &self.residuals
    }

    /// 当前级别的 Jacobian。
    pub fn jacobian(&self) -> &DenseMatrix {
        &self.jacobian
    }
}

/// 按严格优先级提供残差的非线性问题。
pub trait HierarchicalLeastSquaresProblem {
    /// 领域评估错误。
    type Error;

    /// 返回初始参数快照。
    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error>;
    /// 返回参数维数。
    fn variable_count(&self) -> usize;
    /// 返回优先级数量，零号级别拥有最高优先级。
    fn level_count(&self) -> usize;
    /// 评估指定优先级的残差和 Jacobian。
    fn evaluate_level(
        &self,
        level: usize,
        parameters: &[f64],
    ) -> Result<HierarchicalEvaluation, Self::Error>;
}
