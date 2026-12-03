//! 动态对称正定矩阵的 Cholesky 分解。

use super::{DenseMatrix, DenseVector, LinearAlgebraError};

/// 动态对称正定矩阵的下三角 Cholesky 分解。
#[derive(Debug, Clone, PartialEq)]
pub struct DenseCholesky {
    lower: DenseMatrix,
    minimum_diagonal: f64,
    maximum_diagonal: f64,
}

impl DenseCholesky {
    /// 验证对称性并计算 `A = L L^T`。
    pub fn decompose(matrix: &DenseMatrix, tolerance: f64) -> Result<Self, LinearAlgebraError> {
        if matrix.rows() != matrix.columns() {
            return Err(LinearAlgebraError::NonSquareMatrix);
        }
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        let size = matrix.rows();
        let scale = matrix.infinity_norm().max(1.0);
        for row in 0..size {
            for column in 0..row {
                if (matrix[(row, column)] - matrix[(column, row)]).abs() > tolerance * scale {
                    return Err(LinearAlgebraError::NotSymmetric);
                }
            }
        }
        let mut lower = DenseMatrix::zeros(size, size);
        let mut minimum_diagonal = f64::INFINITY;
        let mut maximum_diagonal = 0.0_f64;
        for row in 0..size {
            for column in 0..=row {
                let correction = (0..column)
                    .map(|index| lower[(row, index)] * lower[(column, index)])
                    .sum::<f64>();
                if row == column {
                    let diagonal = matrix[(row, row)] - correction;
                    if diagonal <= tolerance * scale {
                        return Err(LinearAlgebraError::NotPositiveDefinite {
                            leading_minor: row + 1,
                        });
                    }
                    let value = diagonal.sqrt();
                    lower[(row, column)] = value;
                    minimum_diagonal = minimum_diagonal.min(value);
                    maximum_diagonal = maximum_diagonal.max(value);
                } else {
                    lower[(row, column)] =
                        (matrix[(row, column)] - correction) / lower[(column, column)];
                }
            }
        }
        Ok(Self {
            lower,
            minimum_diagonal,
            maximum_diagonal,
        })
    }

    /// 使用分解求解一个右端向量。
    pub fn solve(&self, right_hand_side: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        let size = self.lower.rows();
        if right_hand_side.len() != size {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut solution = right_hand_side.clone();
        for row in 0..size {
            let correction = (0..row)
                .map(|column| self.lower[(row, column)] * solution[column])
                .sum::<f64>();
            solution[row] = (solution[row] - correction) / self.lower[(row, row)];
        }
        for row in (0..size).rev() {
            let correction = (row + 1..size)
                .map(|column| self.lower[(column, row)] * solution[column])
                .sum::<f64>();
            solution[row] = (solution[row] - correction) / self.lower[(row, row)];
        }
        Ok(solution)
    }

    /// 返回基于 Cholesky 对角线的快速条件性估计。
    pub fn diagonal_condition_estimate(&self) -> f64 {
        (self.maximum_diagonal / self.minimum_diagonal).powi(2)
    }
}
