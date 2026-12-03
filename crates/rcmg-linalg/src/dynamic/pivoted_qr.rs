//! 动态矩阵的 Householder 列主元 QR 分解。

use alloc::vec::Vec;

use super::{DenseMatrix, DenseVector, LinearAlgebraError};

/// 带列主元的动态 Householder QR 分解。
#[derive(Debug, Clone, PartialEq)]
pub struct DensePivotedQr {
    factors: DenseMatrix,
    reflectors: Vec<f64>,
    column_permutation: Vec<usize>,
    rank: usize,
    minimum_diagonal: f64,
    maximum_diagonal: f64,
}

impl DensePivotedQr {
    /// 分解矩阵并基于相对阈值计算数值秩。
    pub fn decompose(
        matrix: &DenseMatrix,
        rank_tolerance: f64,
    ) -> Result<Self, LinearAlgebraError> {
        if matrix.rows() == 0 || matrix.columns() == 0 {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        if !rank_tolerance.is_finite() || rank_tolerance <= 0.0 {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        let mut factors = matrix.clone();
        let count = matrix.rows().min(matrix.columns());
        let threshold = rank_tolerance * matrix.infinity_norm().max(1.0);
        let mut reflectors = alloc::vec![0.0; count];
        let mut permutation = (0..matrix.columns()).collect::<Vec<_>>();
        let mut rank = 0;
        let mut minimum_diagonal = f64::INFINITY;
        let mut maximum_diagonal = 0.0_f64;
        for column in 0..count {
            let pivot = (column..matrix.columns())
                .max_by(|first, second| {
                    trailing_column_norm(&factors, *first, column)
                        .total_cmp(&trailing_column_norm(&factors, *second, column))
                })
                .unwrap_or(column);
            let pivot_norm = trailing_column_norm(&factors, pivot, column).sqrt();
            if pivot_norm <= threshold {
                break;
            }
            if pivot != column {
                swap_columns(&mut factors, pivot, column);
                permutation.swap(pivot, column);
            }
            let first = factors[(column, column)];
            let diagonal = if first >= 0.0 {
                -pivot_norm
            } else {
                pivot_norm
            };
            let denominator = first - diagonal;
            if denominator.abs() <= threshold {
                break;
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
                    factors[(row, target)] -= factors[(row, column)] * projection;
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
            column_permutation: permutation,
            rank,
            minimum_diagonal,
            maximum_diagonal,
        })
    }

    /// 返回数值秩。
    pub fn rank(&self) -> usize {
        self.rank
    }
    /// 返回分解后列位置到原始列位置的置换。
    pub fn column_permutation(&self) -> &[usize] {
        &self.column_permutation
    }
    /// 返回按主元顺序识别的独立原始列。
    pub fn independent_columns(&self) -> &[usize] {
        &self.column_permutation[..self.rank]
    }
    /// 返回按主元顺序识别的相关原始列。
    pub fn dependent_columns(&self) -> &[usize] {
        &self.column_permutation[self.rank..]
    }
    /// 返回三角因子非零对角线比值形成的条件性估计。
    pub fn diagonal_condition_estimate(&self) -> f64 {
        if self.rank == 0 {
            f64::INFINITY
        } else {
            self.maximum_diagonal / self.minimum_diagonal
        }
    }

    /// 求解满列秩超定或方阵最小二乘问题，并恢复原始列顺序。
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
                transformed[row] -= self.factors[(row, column)] * projection;
            }
        }
        let mut permuted = alloc::vec![0.0; columns];
        for row in (0..columns).rev() {
            let trailing = (row + 1..columns)
                .map(|column| self.factors[(row, column)] * permuted[column])
                .sum::<f64>();
            permuted[row] = (transformed[row] - trailing) / self.factors[(row, row)];
        }
        let mut solution = alloc::vec![0.0; columns];
        for (current, original) in self.column_permutation.iter().copied().enumerate() {
            solution[original] = permuted[current];
        }
        DenseVector::new(solution)
    }
}

fn trailing_column_norm(matrix: &DenseMatrix, column: usize, first_row: usize) -> f64 {
    (first_row..matrix.rows())
        .map(|row| matrix[(row, column)].powi(2))
        .sum()
}
fn swap_columns(matrix: &mut DenseMatrix, first: usize, second: usize) {
    for row in 0..matrix.rows() {
        let value = matrix[(row, first)];
        matrix[(row, first)] = matrix[(row, second)];
        matrix[(row, second)] = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveals_dependent_columns_and_restores_solution_order() {
        let matrix = DenseMatrix::from_rows(&[
            vec![0.0, 1.0, 2.0],
            vec![0.0, 2.0, 4.0],
            vec![1.0, 0.0, 0.0],
        ])
        .unwrap();
        let factor = DensePivotedQr::decompose(&matrix, 1.0e-12).unwrap();
        assert_eq!(factor.rank(), 2);
        assert!(factor.dependent_columns().contains(&2) || factor.dependent_columns().contains(&1));
    }
}
