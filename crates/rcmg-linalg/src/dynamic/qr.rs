//! 动态矩阵的 Householder QR 分解。

use alloc::vec::Vec;

use super::{DenseMatrix, DenseVector, LinearAlgebraError};

/// 动态稠密矩阵的紧凑 Householder QR 分解。
#[derive(Debug, Clone, PartialEq)]
pub struct DenseQr {
    factors: DenseMatrix,
    reflectors: Vec<f64>,
    rank: usize,
    minimum_diagonal: f64,
    maximum_diagonal: f64,
}

impl DenseQr {
    /// 分解矩阵并依据相对阈值计算数值秩。
    pub fn decompose(
        matrix: &DenseMatrix,
        rank_tolerance: f64,
    ) -> Result<Self, LinearAlgebraError> {
        if !rank_tolerance.is_finite() || rank_tolerance <= 0.0 {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        let mut factors = matrix.clone();
        let count = matrix.rows().min(matrix.columns());
        let threshold = rank_tolerance * matrix.infinity_norm().max(1.0);
        let mut reflectors = alloc::vec![0.0; count];
        let mut rank = 0;
        let mut minimum_diagonal = f64::INFINITY;
        let mut maximum_diagonal = 0.0_f64;
        for column in 0..count {
            let norm = (column..matrix.rows())
                .map(|row| factors[(row, column)].powi(2))
                .sum::<f64>()
                .sqrt();
            if norm <= threshold {
                continue;
            }
            let first = factors[(column, column)];
            let diagonal = if first >= 0.0 { -norm } else { norm };
            let denominator = first - diagonal;
            if denominator.abs() <= threshold {
                continue;
            }
            for row in column + 1..matrix.rows() {
                factors[(row, column)] /= denominator;
            }
            let reflector = (diagonal - first) / diagonal;
            factors[(column, column)] = diagonal;
            reflectors[column] = reflector;
            for target in column + 1..matrix.columns() {
                let mut projection = factors[(column, target)];
                for row in column + 1..matrix.rows() {
                    projection += factors[(row, column)] * factors[(row, target)];
                }
                projection *= reflector;
                factors[(column, target)] -= projection;
                for row in column + 1..matrix.rows() {
                    let updated = factors[(row, target)] - factors[(row, column)] * projection;
                    factors[(row, target)] = updated;
                }
            }
            let magnitude = diagonal.abs();
            minimum_diagonal = minimum_diagonal.min(magnitude);
            maximum_diagonal = maximum_diagonal.max(magnitude);
            rank += 1;
        }
        Ok(Self {
            factors,
            reflectors,
            rank,
            minimum_diagonal,
            maximum_diagonal,
        })
    }

    /// 求解超定或方阵最小二乘问题。
    pub fn solve_least_squares(
        &self,
        right_hand_side: &DenseVector,
    ) -> Result<DenseVector, LinearAlgebraError> {
        let rows = self.factors.rows();
        let columns = self.factors.columns();
        if rows < columns || right_hand_side.len() != rows {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        if self.rank < columns {
            return Err(LinearAlgebraError::Singular { rank: self.rank });
        }
        let mut transformed = right_hand_side.clone();
        for column in 0..columns {
            let mut projection = transformed[column];
            for row in column + 1..rows {
                projection += self.factors[(row, column)] * transformed[row];
            }
            projection *= self.reflectors[column];
            transformed[column] -= projection;
            for row in column + 1..rows {
                let updated = transformed[row] - self.factors[(row, column)] * projection;
                transformed[row] = updated;
            }
        }
        let mut solution = alloc::vec![0.0; columns];
        for row in (0..columns).rev() {
            let mut value = transformed[row];
            for (column, solution_value) in solution.iter().enumerate().skip(row + 1) {
                value -= self.factors[(row, column)] * solution_value;
            }
            solution[row] = value / self.factors[(row, row)];
        }
        DenseVector::new(solution)
    }

    /// 返回数值秩。
    pub fn rank(&self) -> usize {
        self.rank
    }

    /// 返回三角因子对角线比值形成的快速条件性估计。
    pub fn diagonal_condition_estimate(&self) -> f64 {
        if self.rank == 0 {
            f64::INFINITY
        } else {
            self.maximum_diagonal / self.minimum_diagonal
        }
    }
}
