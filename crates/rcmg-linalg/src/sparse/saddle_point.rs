//! 鞍点/KKT 系统到统一稀疏求解器的存储适配。

use alloc::vec::Vec;

use super::{
    CooMatrix, SparseLdltOptions, SparseSolveOptions, SparseSolveReport, SparseSystemKind,
    solve_sparse_system,
};
use crate::{DenseMatrix, DenseVector, LinearAlgebraError, SaddlePointOptions};

/// 将 `[A Jᵀ; J -R]` 组装为 CSR，并通过统一策略求解。
///
/// 该入口与稠密鞍点求解共享 `SaddlePointOptions`，调用方只声明
/// 数学问题，不需要选择 LDLᵀ、GMRES 或预条件器。
pub fn solve_sparse_saddle_point_system(
    primal: &DenseMatrix,
    constraints: &DenseMatrix,
    primal_rhs: &[f64],
    constraint_rhs: &[f64],
    regularization: SaddlePointOptions,
) -> Result<SparseSolveReport, LinearAlgebraError> {
    validate(
        primal,
        constraints,
        primal_rhs,
        constraint_rhs,
        regularization,
    )?;
    let primal_count = primal.rows();
    let constraint_count = constraints.rows();
    let dimension = primal_count + constraint_count;
    let mut system = CooMatrix::new(dimension, dimension);
    for row in 0..primal_count {
        for column in 0..primal_count {
            let mut value = primal[(row, column)];
            if row == column {
                value += regularization.primal_regularization;
            }
            push_nonzero(&mut system, row, column, value)?;
        }
    }
    for constraint in 0..constraint_count {
        let block_index = primal_count + constraint;
        for coordinate in 0..primal_count {
            let value = constraints[(constraint, coordinate)];
            push_nonzero(&mut system, block_index, coordinate, value)?;
            push_nonzero(&mut system, coordinate, block_index, value)?;
        }
        push_nonzero(
            &mut system,
            block_index,
            block_index,
            -regularization.constraint_regularization,
        )?;
    }
    let matrix = system
        .to_csr(0.0)
        .map_err(|_| LinearAlgebraError::InvalidOptions)?;
    let mut right_hand_side = Vec::with_capacity(dimension);
    right_hand_side.extend_from_slice(primal_rhs);
    right_hand_side.extend_from_slice(constraint_rhs);
    let options = SparseSolveOptions {
        ldlt: SparseLdltOptions {
            pivot_tolerance: regularization.pivot_tolerance,
            diagonal_regularization: regularization.pivot_tolerance,
            ..SparseLdltOptions::default()
        },
        ..SparseSolveOptions::default()
    };
    solve_sparse_system(
        &matrix,
        &DenseVector::new(right_hand_side)?,
        SparseSystemKind::SymmetricIndefinite,
        options,
    )
}

fn push_nonzero(
    matrix: &mut CooMatrix,
    row: usize,
    column: usize,
    value: f64,
) -> Result<(), LinearAlgebraError> {
    if value != 0.0 {
        matrix
            .push(row, column, value)
            .map_err(|_| LinearAlgebraError::NonFiniteInput)?;
    }
    Ok(())
}

fn validate(
    primal: &DenseMatrix,
    constraints: &DenseMatrix,
    primal_rhs: &[f64],
    constraint_rhs: &[f64],
    options: SaddlePointOptions,
) -> Result<(), LinearAlgebraError> {
    if primal.rows() != primal.columns() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    if constraints.columns() != primal.columns()
        || primal_rhs.len() != primal.rows()
        || constraint_rhs.len() != constraints.rows()
    {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if !options.primal_regularization.is_finite()
        || options.primal_regularization < 0.0
        || !options.constraint_regularization.is_finite()
        || options.constraint_regularization < 0.0
        || !options.pivot_tolerance.is_finite()
        || options.pivot_tolerance <= 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}
