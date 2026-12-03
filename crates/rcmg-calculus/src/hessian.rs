//! 动态维梯度函数的对称有限差分 Hessian。

use alloc::vec::Vec;
use core::convert::Infallible;

use rcmg_linalg::{DenseMatrix, DenseVector};

use crate::{
    FiniteDifferenceError, FiniteDifferenceEvaluationError, FiniteDifferenceOptions,
    FiniteDifferenceScheme, try_finite_difference_jacobian,
};

/// 动态 Hessian 评估结果。
#[derive(Debug, Clone, PartialEq)]
pub struct FiniteDifferenceHessianReport {
    /// 基准点处的梯度。
    pub gradient: DenseVector,
    /// 对非对称舍入误差进行平均后的 Hessian。
    pub hessian: DenseMatrix,
    /// 包含基准梯度在内的梯度评估次数。
    pub gradient_evaluations: usize,
    /// 实际使用的差分格式。
    pub scheme: FiniteDifferenceScheme,
}

/// 计算不可失败梯度函数的对称有限差分 Hessian。
pub fn finite_difference_hessian<F>(
    point: &[f64],
    mut gradient: F,
    options: FiniteDifferenceOptions,
) -> Result<FiniteDifferenceHessianReport, FiniteDifferenceError>
where
    F: FnMut(&[f64]) -> Vec<f64>,
{
    match try_finite_difference_hessian(
        point,
        |values| Ok::<_, Infallible>(gradient(values)),
        options,
    ) {
        Ok(report) => Ok(report),
        Err(FiniteDifferenceEvaluationError::FiniteDifference(error)) => Err(error),
        Err(FiniteDifferenceEvaluationError::Evaluation(error)) => match error {},
    }
}

/// 计算可失败梯度函数的对称有限差分 Hessian。
pub fn try_finite_difference_hessian<F, E>(
    point: &[f64],
    gradient: F,
    options: FiniteDifferenceOptions,
) -> Result<FiniteDifferenceHessianReport, FiniteDifferenceEvaluationError<E>>
where
    F: FnMut(&[f64]) -> Result<Vec<f64>, E>,
{
    let report = try_finite_difference_jacobian(point, gradient, options)?;
    if report.values.len() != point.len() {
        return Err(FiniteDifferenceEvaluationError::FiniteDifference(
            FiniteDifferenceError::OutputDimensionChanged,
        ));
    }
    let mut rows = report.jacobian.to_rows();
    for row in 0..rows.len() {
        let (upper_rows, current_and_lower_rows) = rows.split_at_mut(row);
        let current_row = &mut current_and_lower_rows[0];
        let diagonal_index = upper_rows.len();
        for (column, upper_row) in upper_rows.iter_mut().enumerate() {
            let symmetric = 0.5 * current_row[column] + 0.5 * upper_row[diagonal_index];
            current_row[column] = symmetric;
            upper_row[diagonal_index] = symmetric;
        }
    }
    let hessian = DenseMatrix::from_rows(&rows).map_err(|_| {
        FiniteDifferenceEvaluationError::FiniteDifference(FiniteDifferenceError::NonFiniteOutput)
    })?;
    Ok(FiniteDifferenceHessianReport {
        gradient: report.values,
        hessian,
        gradient_evaluations: report.function_evaluations,
        scheme: report.scheme,
    })
}
