//! 基于 [`FloatScalar`] 的泛型动态维稠密线性求解。

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::FloatScalar;

use crate::finite::is_finite;

/// 泛型稠密线性求解报告。
#[derive(Debug, Clone, PartialEq)]
pub struct GenericLinearSolveReport<T: FloatScalar> {
    /// 方程解。
    pub solution: Vec<T>,
    /// 通过主元确认的数值秩。
    pub rank: usize,
    /// 最大与最小主元绝对值之比。
    pub pivot_condition_estimate: T,
}

/// 泛型稠密线性系统定义或求解错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenericLinearSolveError {
    /// 系统不是非空方阵或右端项长度不一致。
    DimensionMismatch,
    /// 输入包含 NaN 或无穷值。
    NonFiniteInput,
    /// 主元容差不是正有限数。
    InvalidTolerance,
    /// 系统在指定容差下欠秩。
    RankDeficient {
        /// 已确认的数值秩。
        rank: usize,
    },
}

impl fmt::Display for GenericLinearSolveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch => formatter.write_str("泛型稠密线性系统维数不一致"),
            Self::NonFiniteInput => formatter.write_str("泛型稠密线性系统包含非有限值"),
            Self::InvalidTolerance => formatter.write_str("泛型稠密线性系统主元容差非法"),
            Self::RankDeficient { rank } => write!(formatter, "泛型稠密线性系统欠秩：rank={rank}"),
        }
    }
}

impl std::error::Error for GenericLinearSolveError {}

/// 使用带部分主元选择的 LU 消元求解泛型方阵系统。
pub fn solve_generic_linear_system<T: FloatScalar>(
    matrix: &[Vec<T>],
    right_hand_side: &[T],
    pivot_tolerance: T,
) -> Result<GenericLinearSolveReport<T>, GenericLinearSolveError> {
    let dimension = matrix.len();
    if dimension == 0
        || right_hand_side.len() != dimension
        || matrix.iter().any(|row| row.len() != dimension)
    {
        return Err(GenericLinearSolveError::DimensionMismatch);
    }
    if !is_finite(pivot_tolerance) || pivot_tolerance <= T::zero() {
        return Err(GenericLinearSolveError::InvalidTolerance);
    }
    if matrix
        .iter()
        .flatten()
        .chain(right_hand_side)
        .any(|value| !is_finite(*value))
    {
        return Err(GenericLinearSolveError::NonFiniteInput);
    }

    let mut coefficients = matrix.to_vec();
    let mut rhs = right_hand_side.to_vec();
    let mut minimum_pivot: Option<T> = None;
    let mut maximum_pivot = T::zero();
    for column in 0..dimension {
        let mut pivot_row = column;
        for row in column + 1..dimension {
            if coefficients[row][column].abs() > coefficients[pivot_row][column].abs() {
                pivot_row = row;
            }
        }
        let pivot = coefficients[pivot_row][column].abs();
        if pivot <= pivot_tolerance {
            return Err(GenericLinearSolveError::RankDeficient { rank: column });
        }
        coefficients.swap(column, pivot_row);
        rhs.swap(column, pivot_row);
        minimum_pivot = Some(minimum_pivot.map_or(pivot, |current| current.min(pivot)));
        maximum_pivot = maximum_pivot.max(pivot);
        let pivot_rhs = rhs[column];
        let (pivot_rows, lower_rows) = coefficients.split_at_mut(column + 1);
        let pivot_coefficients = &pivot_rows[column];
        for (offset, row_coefficients) in lower_rows.iter_mut().enumerate() {
            let row = column + 1 + offset;
            let factor = row_coefficients[column] / pivot_coefficients[column];
            row_coefficients[column] = T::zero();
            for (entry, coefficient) in row_coefficients.iter_mut().enumerate().skip(column + 1) {
                *coefficient = *coefficient - factor * pivot_coefficients[entry];
            }
            rhs[row] = rhs[row] - factor * pivot_rhs;
        }
    }

    let mut solution = vec![T::zero(); dimension];
    for row in (0..dimension).rev() {
        let trailing = (row + 1..dimension).fold(T::zero(), |sum, column| {
            sum + coefficients[row][column] * solution[column]
        });
        solution[row] = (rhs[row] - trailing) / coefficients[row][row];
    }
    Ok(GenericLinearSolveReport {
        solution,
        rank: dimension,
        pivot_condition_estimate: maximum_pivot / minimum_pivot.unwrap_or(maximum_pivot),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_with_partial_pivoting_and_reports_rank() {
        let report = solve_generic_linear_system(
            &[vec![0.0_f64, 2.0], vec![1.0, 1.0]],
            &[4.0, 3.0],
            1.0e-12,
        )
        .unwrap();
        assert_eq!(report.rank, 2);
        assert!((report.solution[0] - 1.0).abs() < 1.0e-12);
        assert!((report.solution[1] - 2.0).abs() < 1.0e-12);
    }
}
