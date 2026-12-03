//! 自动微分函数评估与 Jacobian 装配。

use alloc::vec::Vec;
use core::fmt;

use rcmg_linalg::{CooMatrix, CsrMatrix, DenseVector};

use super::Dual64;

/// 自动微分评估结果。
#[derive(Debug, Clone, PartialEq)]
pub struct AutoDiffEvaluation {
    /// 函数值向量。
    pub values: DenseVector,
    /// 稀疏 Jacobian。
    pub jacobian: CsrMatrix,
}

/// 自动微分装配错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoDiffError {
    /// 输入包含 NaN 或无穷值。
    NonFiniteInput,
    /// 输出值或导数包含 NaN 或无穷值。
    NonFiniteOutput,
    /// 输出导数引用了不存在的独立变量。
    DerivativeIndexOutOfBounds,
    /// 稀疏 Jacobian 结构装配失败。
    SparseAssembly,
}

impl fmt::Display for AutoDiffError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::NonFiniteInput => "自动微分输入包含非有限值",
            Self::NonFiniteOutput => "自动微分输出值或导数包含非有限值",
            Self::DerivativeIndexOutOfBounds => "自动微分导数索引超出输入维数",
            Self::SparseAssembly => "自动微分稀疏 Jacobian 装配失败",
        };
        formatter.write_str(message)
    }
}

/// 可失败函数评估的组合错误。
#[derive(Debug, Clone, PartialEq)]
pub enum AutoDiffEvaluationError<E> {
    /// 领域残差函数返回的错误。
    Evaluation(E),
    /// 自动微分装配错误。
    AutoDiff(AutoDiffError),
}

/// 计算向量函数的值和稀疏 Jacobian。
pub fn evaluate_value_and_jacobian<F>(
    point: &[f64],
    function: F,
) -> Result<AutoDiffEvaluation, AutoDiffError>
where
    F: FnOnce(&[Dual64]) -> Vec<Dual64>,
{
    assemble(point, function(&seed(point)?))
}

/// 计算可失败向量函数的值和稀疏 Jacobian。
pub fn try_evaluate_value_and_jacobian<F, E>(
    point: &[f64],
    function: F,
) -> Result<AutoDiffEvaluation, AutoDiffEvaluationError<E>>
where
    F: FnOnce(&[Dual64]) -> Result<Vec<Dual64>, E>,
{
    let variables = seed(point).map_err(AutoDiffEvaluationError::AutoDiff)?;
    let outputs = function(&variables).map_err(AutoDiffEvaluationError::Evaluation)?;
    assemble(point, outputs).map_err(AutoDiffEvaluationError::AutoDiff)
}

/// 计算标量函数的值和稀疏梯度。
pub fn evaluate_gradient<F>(point: &[f64], function: F) -> Result<(f64, DenseVector), AutoDiffError>
where
    F: FnOnce(&[Dual64]) -> Dual64,
{
    let evaluation =
        evaluate_value_and_jacobian(point, |variables| alloc::vec![function(variables)])?;
    let mut gradient = alloc::vec![0.0; point.len()];
    let start = evaluation.jacobian.row_offsets()[0];
    let end = evaluation.jacobian.row_offsets()[1];
    for entry in start..end {
        gradient[evaluation.jacobian.column_indices()[entry]] = evaluation.jacobian.values()[entry];
    }
    Ok((
        evaluation.values[0],
        DenseVector::new(gradient).map_err(|_| AutoDiffError::NonFiniteOutput)?,
    ))
}

fn seed(point: &[f64]) -> Result<Vec<Dual64>, AutoDiffError> {
    if point.iter().any(|value| !value.is_finite()) {
        return Err(AutoDiffError::NonFiniteInput);
    }
    Ok(point
        .iter()
        .enumerate()
        .map(|(index, value)| Dual64::variable(*value, index))
        .collect())
}

fn assemble(point: &[f64], outputs: Vec<Dual64>) -> Result<AutoDiffEvaluation, AutoDiffError> {
    let mut values = Vec::with_capacity(outputs.len());
    let mut jacobian = CooMatrix::new(outputs.len(), point.len());
    for (row, output) in outputs.iter().enumerate() {
        if !output.value().is_finite() {
            return Err(AutoDiffError::NonFiniteOutput);
        }
        values.push(output.value());
        for entry in output.gradient().entries() {
            if entry.variable >= point.len() {
                return Err(AutoDiffError::DerivativeIndexOutOfBounds);
            }
            if !entry.derivative.is_finite() {
                return Err(AutoDiffError::NonFiniteOutput);
            }
            jacobian
                .push(row, entry.variable, entry.derivative)
                .map_err(|_| AutoDiffError::SparseAssembly)?;
        }
    }
    Ok(AutoDiffEvaluation {
        values: DenseVector::new(values).map_err(|_| AutoDiffError::NonFiniteOutput)?,
        jacobian: jacobian
            .to_csr(0.0)
            .map_err(|_| AutoDiffError::SparseAssembly)?,
    })
}
