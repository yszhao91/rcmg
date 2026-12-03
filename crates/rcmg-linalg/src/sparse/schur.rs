//! 块对角次变量系统的 Schur 补消元。

use alloc::vec::Vec;

use crate::{DenseCholesky, DenseLu, DenseMatrix, DenseVector, LinearAlgebraError};

/// 一个可独立消元的次变量块 `C_i` 及其主变量耦合 `E_i`。
#[derive(Debug, Clone, PartialEq)]
pub struct SchurEliminationBlock {
    /// 对称正定次变量块 `C_i`。
    pub diagonal: DenseMatrix,
    /// 主变量到次变量的耦合矩阵 `E_i`，尺寸为 `primary × secondary`。
    pub coupling: DenseMatrix,
    /// 次变量右端向量。
    pub right_hand_side: DenseVector,
}

/// Schur 补求解参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SchurComplementOptions {
    /// 分解相对阈值。
    pub tolerance: f64,
    /// 添加到所有对角块的非负正则量。
    pub regularization: f64,
}

impl Default for SchurComplementOptions {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-12,
            regularization: 1.0e-12,
        }
    }
}

/// Schur 约化系统采用的最终分解。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchurReducedSolver {
    /// 对称正定 Cholesky 分解。
    Cholesky,
    /// Cholesky 失败后的带部分主元 LU。
    PartialPivotLu,
}

/// 块 Schur 补求解结果与诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct SchurComplementReport {
    /// 主变量解。
    pub primary_solution: DenseVector,
    /// 与输入块顺序一致的次变量解。
    pub secondary_solutions: Vec<DenseVector>,
    /// Schur 约化系统维数。
    pub reduced_dimension: usize,
    /// 被局部消元的变量总数。
    pub eliminated_dimension: usize,
    /// 原始完整分块系统的二范数残差。
    pub residual_norm: f64,
    /// 所有局部分解及约化分解中的最大快速条件性估计。
    pub condition_estimate: f64,
    /// 约化系统最终采用的分解。
    pub reduced_solver: SchurReducedSolver,
}

/// 对块箭头型线性系统执行局部消元和 Schur 补求解。
pub fn solve_block_schur(
    primary: &DenseMatrix,
    primary_right_hand_side: &DenseVector,
    blocks: &[SchurEliminationBlock],
    options: SchurComplementOptions,
) -> Result<SchurComplementReport, LinearAlgebraError> {
    validate(primary, primary_right_hand_side, blocks, options)?;
    let primary_size = primary.rows();
    let mut reduced = regularized(primary, options.regularization);
    let mut reduced_rhs = primary_right_hand_side.clone();
    let mut local_data = Vec::with_capacity(blocks.len());
    let mut condition = 0.0_f64;
    let mut eliminated = 0;
    for block in blocks {
        let diagonal = regularized(&block.diagonal, options.regularization);
        let factor = DenseCholesky::decompose(&diagonal, options.tolerance)?;
        condition = condition.max(factor.diagonal_condition_estimate());
        let inverse_rhs = factor.solve(&block.right_hand_side)?;
        let correction = block.coupling.multiply_vector(&inverse_rhs)?;
        for row in 0..primary_size {
            reduced_rhs[row] -= correction[row];
        }
        let secondary = block.diagonal.rows();
        let mut inverse_coupling = DenseMatrix::zeros(secondary, primary_size);
        for column in 0..primary_size {
            let right = DenseVector::new(
                (0..secondary)
                    .map(|row| block.coupling[(column, row)])
                    .collect(),
            )?;
            let solved = factor.solve(&right)?;
            for row in 0..secondary {
                inverse_coupling[(row, column)] = solved[row];
            }
        }
        for row in 0..primary_size {
            for column in 0..primary_size {
                let value = (0..secondary)
                    .map(|index| block.coupling[(row, index)] * inverse_coupling[(index, column)])
                    .sum::<f64>();
                reduced[(row, column)] -= value;
            }
        }
        eliminated += secondary;
        local_data.push((inverse_rhs, inverse_coupling));
    }
    let (primary_solution, reduced_solver, reduced_condition) =
        match DenseCholesky::decompose(&reduced, options.tolerance) {
            Ok(factor) => {
                let estimate = factor.diagonal_condition_estimate();
                (
                    factor.solve(&reduced_rhs)?,
                    SchurReducedSolver::Cholesky,
                    estimate,
                )
            }
            Err(_) => {
                let factor = DenseLu::decompose(&reduced, options.tolerance)?;
                let estimate = factor.pivot_condition_estimate();
                (
                    factor.solve(&reduced_rhs)?,
                    SchurReducedSolver::PartialPivotLu,
                    estimate,
                )
            }
        };
    condition = condition.max(reduced_condition);
    let mut secondary_solutions = Vec::with_capacity(blocks.len());
    for (inverse_rhs, inverse_coupling) in local_data {
        let correction = inverse_coupling.multiply_vector(&primary_solution)?;
        secondary_solutions.push(DenseVector::new(
            inverse_rhs
                .as_slice()
                .iter()
                .zip(correction.as_slice())
                .map(|(left, right)| left - right)
                .collect(),
        )?);
    }
    let residual_norm = full_residual(
        primary,
        primary_right_hand_side,
        blocks,
        &primary_solution,
        &secondary_solutions,
    )?;
    Ok(SchurComplementReport {
        primary_solution,
        secondary_solutions,
        reduced_dimension: primary_size,
        eliminated_dimension: eliminated,
        residual_norm,
        condition_estimate: condition,
        reduced_solver,
    })
}

fn validate(
    primary: &DenseMatrix,
    rhs: &DenseVector,
    blocks: &[SchurEliminationBlock],
    options: SchurComplementOptions,
) -> Result<(), LinearAlgebraError> {
    if primary.rows() != primary.columns() || rhs.len() != primary.rows() {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if !options.tolerance.is_finite()
        || options.tolerance <= 0.0
        || !options.regularization.is_finite()
        || options.regularization < 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    for block in blocks {
        let secondary = block.diagonal.rows();
        if block.diagonal.columns() != secondary
            || block.coupling.rows() != primary.rows()
            || block.coupling.columns() != secondary
            || block.right_hand_side.len() != secondary
        {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
    }
    Ok(())
}

fn regularized(matrix: &DenseMatrix, amount: f64) -> DenseMatrix {
    let mut result = matrix.clone();
    for index in 0..matrix.rows().min(matrix.columns()) {
        result[(index, index)] += amount;
    }
    result
}

fn full_residual(
    primary: &DenseMatrix,
    primary_rhs: &DenseVector,
    blocks: &[SchurEliminationBlock],
    primary_solution: &DenseVector,
    secondary: &[DenseVector],
) -> Result<f64, LinearAlgebraError> {
    let mut first = primary.multiply_vector(primary_solution)?;
    for (block, solution) in blocks.iter().zip(secondary) {
        let value = block.coupling.multiply_vector(solution)?;
        for index in 0..first.len() {
            first[index] += value[index];
        }
    }
    let mut norm_squared = first
        .as_slice()
        .iter()
        .zip(primary_rhs.as_slice())
        .map(|(left, right)| (left - right) * (left - right))
        .sum::<f64>();
    for (block, solution) in blocks.iter().zip(secondary) {
        let mut value = block.diagonal.multiply_vector(solution)?;
        for row in 0..block.diagonal.rows() {
            value[row] += (0..primary_solution.len())
                .map(|column| block.coupling[(column, row)] * primary_solution[column])
                .sum::<f64>();
            norm_squared += (value[row] - block.right_hand_side[row]).powi(2);
        }
    }
    Ok(norm_squared.sqrt())
}
