//! 基于增广 QR 的 Tikhonov 阻尼最小二乘。

use alloc::vec;
use core::fmt;

use super::{
    DenseMatrix, DenseVector, LinearAlgebraError, LinearSolveOptions, LinearSolveReport,
    solve_least_squares,
};

/// 阻尼最小二乘定义或求解错误。
#[derive(Debug)]
pub enum DampedLeastSquaresError {
    /// Jacobian 与右端项维数不一致或问题为空。
    DimensionMismatch,
    /// 阻尼系数不是非负有限数。
    InvalidDamping,
    /// 增广矩阵构造或 QR 求解失败。
    LinearSolve(LinearAlgebraError),
}

impl fmt::Display for DampedLeastSquaresError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch => {
                formatter.write_str("阻尼最小二乘 Jacobian 与右端项维数不一致")
            }
            Self::InvalidDamping => formatter.write_str("阻尼最小二乘系数必须是非负有限数"),
            Self::LinearSolve(error) => write!(formatter, "阻尼最小二乘 QR 求解失败：{error}"),
        }
    }
}

impl std::error::Error for DampedLeastSquaresError {}

/// 求解 `min ||Jx-b||² + damping² ||x||²`。
///
/// 使用增广系统 `[J; damping*I] x ~= [b; 0]`，避免显式形成会平方条件数的
/// `J^T J`。返回报告沿用统一稠密线性求解诊断。
pub fn solve_damped_least_squares(
    jacobian: &DenseMatrix,
    right_hand_side: &DenseVector,
    damping: f64,
    options: LinearSolveOptions,
) -> Result<LinearSolveReport, DampedLeastSquaresError> {
    let rows = jacobian.rows();
    let columns = jacobian.columns();
    if rows == 0 || columns == 0 || right_hand_side.as_slice().len() != rows {
        return Err(DampedLeastSquaresError::DimensionMismatch);
    }
    if !damping.is_finite() || damping < 0.0 {
        return Err(DampedLeastSquaresError::InvalidDamping);
    }

    let augmented_rows = rows
        .checked_add(columns)
        .ok_or(DampedLeastSquaresError::DimensionMismatch)?;
    let value_count = augmented_rows
        .checked_mul(columns)
        .ok_or(DampedLeastSquaresError::DimensionMismatch)?;
    let mut values = vec![0.0; value_count];
    for row in 0..rows {
        for column in 0..columns {
            values[row * columns + column] = jacobian[(row, column)];
        }
    }
    for index in 0..columns {
        values[(rows + index) * columns + index] = damping;
    }
    let augmented_matrix = DenseMatrix::new(augmented_rows, columns, values)
        .map_err(DampedLeastSquaresError::LinearSolve)?;
    let augmented_rhs = DenseVector::new(
        right_hand_side
            .as_slice()
            .iter()
            .copied()
            .chain(core::iter::repeat_n(0.0, columns))
            .collect(),
    )
    .map_err(DampedLeastSquaresError::LinearSolve)?;
    solve_least_squares(&augmented_matrix, &augmented_rhs, options)
        .map_err(DampedLeastSquaresError::LinearSolve)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damping_stabilizes_rank_deficient_problem() {
        let jacobian = DenseMatrix::from_rows(&[vec![1.0, 1.0], vec![2.0, 2.0]]).unwrap();
        let rhs = DenseVector::new(vec![2.0, 4.0]).unwrap();
        let report =
            solve_damped_least_squares(&jacobian, &rhs, 1.0e-3, LinearSolveOptions::default())
                .unwrap();
        let solution = report.solution.as_slice();
        assert!((solution[0] + solution[1] - 2.0).abs() < 1.0e-5);
    }
}
