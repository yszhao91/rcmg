//! 向量函数的值、稀疏 Jacobian 与逐残差稀疏 Hessian 装配。

use alloc::vec::Vec;

use rcmg_linalg::{CooMatrix, CsrMatrix, DenseVector};

use super::{AutoDiffError, AutoDiffEvaluationError, SecondOrderDual64};

/// 二阶自动微分向量评估结果。
#[derive(Debug, Clone, PartialEq)]
pub struct SecondOrderAutoDiffEvaluation {
    /// 函数值向量。
    pub values: DenseVector,
    /// 一阶稀疏 Jacobian。
    pub jacobian: CsrMatrix,
    /// 每个输出分量对应的对称稀疏 Hessian。
    pub hessians: Vec<CsrMatrix>,
}

/// 计算向量函数的值、Jacobian 和逐输出 Hessian。
pub fn evaluate_value_jacobian_hessians<F>(
    point: &[f64],
    function: F,
) -> Result<SecondOrderAutoDiffEvaluation, AutoDiffError>
where
    F: FnOnce(&[SecondOrderDual64]) -> Vec<SecondOrderDual64>,
{
    assemble(point, function(&seed(point)?))
}

/// 计算可失败向量函数的值、Jacobian 和逐输出 Hessian。
pub fn try_evaluate_value_jacobian_hessians<F, E>(
    point: &[f64],
    function: F,
) -> Result<SecondOrderAutoDiffEvaluation, AutoDiffEvaluationError<E>>
where
    F: FnOnce(&[SecondOrderDual64]) -> Result<Vec<SecondOrderDual64>, E>,
{
    let variables = seed(point).map_err(AutoDiffEvaluationError::AutoDiff)?;
    let outputs = function(&variables).map_err(AutoDiffEvaluationError::Evaluation)?;
    assemble(point, outputs).map_err(AutoDiffEvaluationError::AutoDiff)
}

fn seed(point: &[f64]) -> Result<Vec<SecondOrderDual64>, AutoDiffError> {
    if point.iter().any(|value| !value.is_finite()) {
        return Err(AutoDiffError::NonFiniteInput);
    }
    Ok(point
        .iter()
        .enumerate()
        .map(|(index, value)| SecondOrderDual64::variable(*value, index))
        .collect())
}

fn assemble(
    point: &[f64],
    outputs: Vec<SecondOrderDual64>,
) -> Result<SecondOrderAutoDiffEvaluation, AutoDiffError> {
    let mut values = Vec::with_capacity(outputs.len());
    let mut jacobian = CooMatrix::new(outputs.len(), point.len());
    let mut hessians = Vec::with_capacity(outputs.len());
    for (row, output) in outputs.iter().enumerate() {
        if !output.value().is_finite() {
            return Err(AutoDiffError::NonFiniteOutput);
        }
        values.push(output.value());
        for entry in output.gradient().entries() {
            validate_entry(entry.variable, entry.derivative, point.len())?;
            jacobian
                .push(row, entry.variable, entry.derivative)
                .map_err(|_| AutoDiffError::SparseAssembly)?;
        }
        let mut hessian = CooMatrix::new(point.len(), point.len());
        for entry in output.hessian().entries() {
            validate_entry(entry.row, entry.derivative, point.len())?;
            validate_entry(entry.column, entry.derivative, point.len())?;
            hessian
                .push(entry.row, entry.column, entry.derivative)
                .map_err(|_| AutoDiffError::SparseAssembly)?;
            if entry.row != entry.column {
                hessian
                    .push(entry.column, entry.row, entry.derivative)
                    .map_err(|_| AutoDiffError::SparseAssembly)?;
            }
        }
        hessians.push(
            hessian
                .to_csr(0.0)
                .map_err(|_| AutoDiffError::SparseAssembly)?,
        );
    }
    Ok(SecondOrderAutoDiffEvaluation {
        values: DenseVector::new(values).map_err(|_| AutoDiffError::NonFiniteOutput)?,
        jacobian: jacobian
            .to_csr(0.0)
            .map_err(|_| AutoDiffError::SparseAssembly)?,
        hessians,
    })
}

fn validate_entry(index: usize, value: f64, dimension: usize) -> Result<(), AutoDiffError> {
    if index >= dimension {
        return Err(AutoDiffError::DerivativeIndexOutOfBounds);
    }
    if !value.is_finite() {
        return Err(AutoDiffError::NonFiniteOutput);
    }
    Ok(())
}
