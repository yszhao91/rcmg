//! 约束优化、机构和接触问题共享的鞍点线性系统。

use core::fmt;

use super::{
    DenseMatrix, DenseVector, LinearAlgebraError, LinearSolveOptions, LinearSolveReport,
    solve_linear_system,
};

/// 鞍点系统组装与线性求解配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SaddlePointOptions {
    /// 原始变量块 `A` 的对角正则量。
    pub primal_regularization: f64,
    /// 约束乘子块使用的正则量，实际写入 `-R`。
    pub constraint_regularization: f64,
    /// 稠密线性求解主元容差。
    pub pivot_tolerance: f64,
}

impl Default for SaddlePointOptions {
    fn default() -> Self {
        Self {
            primal_regularization: 0.0,
            constraint_regularization: 1.0e-12,
            pivot_tolerance: 1.0e-14,
        }
    }
}

/// 鞍点系统定义或求解错误。
#[derive(Debug, Clone, PartialEq)]
pub enum SaddlePointError {
    /// 原始矩阵、Jacobian 或右端项维数不一致。
    DimensionMismatch,
    /// 正则量或主元容差不是合法有限数。
    InvalidOptions,
    /// 底层稠密线性求解失败。
    LinearSolve(LinearAlgebraError),
}

impl fmt::Display for SaddlePointError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch => formatter.write_str("鞍点系统矩阵与右端项维数不一致"),
            Self::InvalidOptions => formatter.write_str("鞍点系统正则量或主元容差非法"),
            Self::LinearSolve(error) => write!(formatter, "鞍点线性系统求解失败：{error}"),
        }
    }
}

impl std::error::Error for SaddlePointError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::LinearSolve(error) => Some(error),
            _ => None,
        }
    }
}

/// 求解标准鞍点系统。
///
/// 系统形式为 `[[A, J^T], [J, -R]] [x, lambda] = [a, c]`。返回报告中的
/// 解向量前 `A.rows()` 项为原始变量，后 `J.rows()` 项为约束乘子。
pub fn solve_saddle_point_system(
    primal_matrix: &DenseMatrix,
    constraint_jacobian: &DenseMatrix,
    primal_right_hand_side: &[f64],
    constraint_right_hand_side: &[f64],
    options: SaddlePointOptions,
) -> Result<LinearSolveReport, SaddlePointError> {
    let primal_count = primal_matrix.rows();
    let constraint_count = constraint_jacobian.rows();
    if primal_count == 0
        || primal_matrix.columns() != primal_count
        || constraint_jacobian.columns() != primal_count
        || primal_right_hand_side.len() != primal_count
        || constraint_right_hand_side.len() != constraint_count
    {
        return Err(SaddlePointError::DimensionMismatch);
    }
    if !options.primal_regularization.is_finite()
        || options.primal_regularization < 0.0
        || !options.constraint_regularization.is_finite()
        || options.constraint_regularization < 0.0
        || !options.pivot_tolerance.is_finite()
        || options.pivot_tolerance <= 0.0
    {
        return Err(SaddlePointError::InvalidOptions);
    }

    let size = primal_count
        .checked_add(constraint_count)
        .ok_or(SaddlePointError::DimensionMismatch)?;
    let mut system = DenseMatrix::zeros(size, size);
    for row in 0..primal_count {
        for column in 0..primal_count {
            system[(row, column)] = primal_matrix[(row, column)];
        }
        system[(row, row)] += options.primal_regularization;
    }
    for constraint in 0..constraint_count {
        let system_row = primal_count + constraint;
        for variable in 0..primal_count {
            let value = constraint_jacobian[(constraint, variable)];
            system[(system_row, variable)] = value;
            system[(variable, system_row)] = value;
        }
        system[(system_row, system_row)] = -options.constraint_regularization;
    }

    let right_hand_side = DenseVector::new(
        primal_right_hand_side
            .iter()
            .copied()
            .chain(constraint_right_hand_side.iter().copied())
            .collect(),
    )
    .map_err(SaddlePointError::LinearSolve)?;
    solve_linear_system(
        &system,
        &right_hand_side,
        LinearSolveOptions {
            pivot_tolerance: options.pivot_tolerance,
            diagonal_regularization: 0.0,
        },
    )
    .map_err(SaddlePointError::LinearSolve)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_one_constraint_saddle_point_system() {
        let primal = DenseMatrix::from_rows(&[vec![2.0, 0.0], vec![0.0, 2.0]]).unwrap();
        let jacobian = DenseMatrix::from_rows(&[vec![1.0, 1.0]]).unwrap();
        let report = solve_saddle_point_system(
            &primal,
            &jacobian,
            &[0.0, 0.0],
            &[1.0],
            SaddlePointOptions {
                constraint_regularization: 0.0,
                ..Default::default()
            },
        )
        .unwrap();
        assert!((report.solution.as_slice()[0] - 0.5).abs() < 1.0e-10);
        assert!((report.solution.as_slice()[1] - 0.5).abs() < 1.0e-10);
    }
}
