//! 动态稠密线性系统分解、求解与诊断。

use alloc::vec::Vec;

use super::{DenseMatrix, DenseQr, DenseVector, LinearAlgebraError};

/// 线性求解算法标识。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinearSolveAlgorithm {
    /// 带部分主元选择的 LU 分解。
    PartialPivotLu,
    /// 正规方程与带部分主元选择的 LU 分解。
    NormalEquationsLu,
    /// Householder QR 最小二乘。
    HouseholderQr,
}

/// 线性求解选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearSolveOptions {
    /// 相对于矩阵无穷范数的最小主元阈值。
    pub pivot_tolerance: f64,
    /// 最小二乘正规方程的对角正则量。
    pub diagonal_regularization: f64,
}

impl Default for LinearSolveOptions {
    fn default() -> Self {
        Self {
            pivot_tolerance: 1.0e-12,
            diagonal_regularization: 1.0e-12,
        }
    }
}

/// 一次线性求解的结果与数值诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct LinearSolveReport {
    /// 解向量。
    pub solution: DenseVector,
    /// 数值秩。
    pub rank: usize,
    /// 最大主元与最小主元之比，仅作为快速条件性估计。
    pub pivot_condition_estimate: f64,
    /// 原方程的二范数残差。
    pub residual_norm: f64,
    /// 实际采用的算法。
    pub algorithm: LinearSolveAlgorithm,
}

/// 动态方阵的带部分主元 LU 分解。
#[derive(Debug, Clone, PartialEq)]
pub struct DenseLu {
    factors: DenseMatrix,
    swaps: Vec<usize>,
    rank: usize,
    minimum_pivot: f64,
    maximum_pivot: f64,
}

impl DenseLu {
    /// 分解动态方阵。
    pub fn decompose(
        matrix: &DenseMatrix,
        pivot_tolerance: f64,
    ) -> Result<Self, LinearAlgebraError> {
        if matrix.rows() != matrix.columns() {
            return Err(LinearAlgebraError::NonSquareMatrix);
        }
        if !pivot_tolerance.is_finite() || pivot_tolerance <= 0.0 {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        let size = matrix.rows();
        let threshold = pivot_tolerance * matrix.infinity_norm().max(1.0);
        let mut factors = matrix.clone();
        let mut swaps = Vec::with_capacity(size);
        let mut minimum_pivot = f64::INFINITY;
        let mut maximum_pivot = 0.0_f64;
        for column in 0..size {
            let pivot_row = (column..size)
                .max_by(|left, right| {
                    factors[(*left, column)]
                        .abs()
                        .total_cmp(&factors[(*right, column)].abs())
                })
                .ok_or(LinearAlgebraError::Singular { rank: column })?;
            let pivot = factors[(pivot_row, column)].abs();
            if pivot <= threshold {
                return Err(LinearAlgebraError::Singular { rank: column });
            }
            swaps.push(pivot_row);
            if pivot_row != column {
                for index in 0..size {
                    let value = factors[(column, index)];
                    factors[(column, index)] = factors[(pivot_row, index)];
                    factors[(pivot_row, index)] = value;
                }
            }
            minimum_pivot = minimum_pivot.min(pivot);
            maximum_pivot = maximum_pivot.max(pivot);
            for row in column + 1..size {
                factors[(row, column)] /= factors[(column, column)];
                let multiplier = factors[(row, column)];
                for index in column + 1..size {
                    let updated = factors[(row, index)] - multiplier * factors[(column, index)];
                    factors[(row, index)] = updated;
                }
            }
        }
        Ok(Self {
            factors,
            swaps,
            rank: size,
            minimum_pivot,
            maximum_pivot,
        })
    }

    /// 使用已有分解求解一个右端向量。
    pub fn solve(&self, right_hand_side: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        let size = self.factors.rows();
        if right_hand_side.len() != size {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut solution = right_hand_side.clone();
        for (column, pivot_row) in self.swaps.iter().copied().enumerate() {
            if pivot_row != column {
                let value = solution[column];
                solution[column] = solution[pivot_row];
                solution[pivot_row] = value;
            }
        }
        for row in 0..size {
            for column in 0..row {
                let updated = solution[row] - self.factors[(row, column)] * solution[column];
                solution[row] = updated;
            }
        }
        for row in (0..size).rev() {
            for column in row + 1..size {
                let updated = solution[row] - self.factors[(row, column)] * solution[column];
                solution[row] = updated;
            }
            solution[row] /= self.factors[(row, row)];
        }
        Ok(solution)
    }

    /// 返回数值秩。
    pub fn rank(&self) -> usize {
        self.rank
    }

    /// 返回快速主元条件性估计。
    pub fn pivot_condition_estimate(&self) -> f64 {
        self.maximum_pivot / self.minimum_pivot
    }
}

/// 求解动态稠密线性方程组。
pub fn solve_linear_system(
    matrix: &DenseMatrix,
    right_hand_side: &DenseVector,
    options: LinearSolveOptions,
) -> Result<LinearSolveReport, LinearAlgebraError> {
    validate_options(options)?;
    let decomposition = DenseLu::decompose(matrix, options.pivot_tolerance)?;
    let solution = decomposition.solve(right_hand_side)?;
    report(
        matrix,
        right_hand_side,
        solution,
        decomposition.rank(),
        decomposition.pivot_condition_estimate(),
        LinearSolveAlgorithm::PartialPivotLu,
    )
}

/// 通过 Householder QR 求解动态稠密最小二乘问题。
pub fn solve_least_squares(
    matrix: &DenseMatrix,
    right_hand_side: &DenseVector,
    options: LinearSolveOptions,
) -> Result<LinearSolveReport, LinearAlgebraError> {
    validate_options(options)?;
    if matrix.rows() != right_hand_side.len() {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    let decomposition = DenseQr::decompose(matrix, options.pivot_tolerance)?;
    let solution = decomposition.solve_least_squares(right_hand_side)?;
    report(
        matrix,
        right_hand_side,
        solution,
        decomposition.rank(),
        decomposition.diagonal_condition_estimate(),
        LinearSolveAlgorithm::HouseholderQr,
    )
}

fn report(
    matrix: &DenseMatrix,
    right_hand_side: &DenseVector,
    solution: DenseVector,
    rank: usize,
    condition_estimate: f64,
    algorithm: LinearSolveAlgorithm,
) -> Result<LinearSolveReport, LinearAlgebraError> {
    let prediction = matrix.multiply_vector(&solution)?;
    let residual_norm = prediction
        .as_slice()
        .iter()
        .zip(right_hand_side.as_slice())
        .map(|(left, right)| (left - right) * (left - right))
        .sum::<f64>()
        .sqrt();
    Ok(LinearSolveReport {
        solution,
        rank,
        pivot_condition_estimate: condition_estimate,
        residual_norm,
        algorithm,
    })
}

fn validate_options(options: LinearSolveOptions) -> Result<(), LinearAlgebraError> {
    if !options.pivot_tolerance.is_finite()
        || options.pivot_tolerance <= 0.0
        || !options.diagonal_regularization.is_finite()
        || options.diagonal_regularization < 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}
