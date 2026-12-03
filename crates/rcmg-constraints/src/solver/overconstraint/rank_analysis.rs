//! 约束 Jacobian 到公共秩揭示分解的适配。

use super::model::SVDResult;
use alloc::vec::Vec;
use rcmg_linalg::{DenseMatrix, DensePivotedQr, DenseSvd, DenseSvdOptions, LinearAlgebraError};

pub(super) fn qr_rank_with_row_pivoting(
    matrix: &DenseMatrix,
    tolerance: f32,
) -> Result<(usize, Vec<usize>), LinearAlgebraError> {
    validate(matrix, tolerance)?;
    let factor =
        DensePivotedQr::decompose(&matrix.transpose(), f64::from(tolerance.max(f32::EPSILON)))?;
    Ok((factor.rank(), factor.column_permutation().to_vec()))
}

pub(super) fn partition_constraint_rows(
    matrix: &DenseMatrix,
    rank: usize,
    tolerance: f32,
) -> Result<(Vec<usize>, Vec<usize>), LinearAlgebraError> {
    let (_, permutation) = qr_rank_with_row_pivoting(matrix, tolerance)?;
    partition_row_permutation(&permutation, rank)
}

/// 复用已经获得的公共QR主元顺序，QR模式不为详细索引重复分解。
pub(super) fn partition_row_permutation(
    permutation: &[usize],
    rank: usize,
) -> Result<(Vec<usize>, Vec<usize>), LinearAlgebraError> {
    if rank > permutation.len() {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    let mut independent = permutation[..rank].to_vec();
    let mut redundant = permutation[rank..].to_vec();
    independent.sort_unstable();
    redundant.sort_unstable();
    Ok((redundant, independent))
}

pub(super) fn compute_svd(
    matrix: &DenseMatrix,
    tolerance: f32,
    maximum_sweeps: usize,
) -> Result<SVDResult, LinearAlgebraError> {
    validate(matrix, tolerance)?;
    let decomposition = DenseSvd::decompose(
        matrix,
        DenseSvdOptions {
            relative_tolerance: f64::from(tolerance.max(f32::EPSILON)),
            maximum_sweeps,
        },
    )?;
    if !decomposition.converged() {
        return Err(LinearAlgebraError::NoConvergence);
    }
    let right = decomposition.right_vectors();
    let mut transposed = DenseMatrix::zeros(right.columns(), right.rows());
    for row in 0..right.rows() {
        for column in 0..right.columns() {
            transposed[(column, row)] = right[(row, column)];
        }
    }
    let singular_values = decomposition
        .singular_values()
        .iter()
        .map(|&value| {
            let narrowed = value as f32;
            if !narrowed.is_finite() || (value != 0.0 && narrowed == 0.0) {
                Err(LinearAlgebraError::NumericalRange)
            } else {
                Ok(narrowed)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SVDResult {
        u: decomposition.left_vectors().clone(),
        singular_values,
        v_t: transposed,
    })
}

/// Jacobian由f32语义组装且可通过IndexMut写入，进入公共分解前验证真实数据。
fn validate(matrix: &DenseMatrix, tolerance: f32) -> Result<(), LinearAlgebraError> {
    if !tolerance.is_finite() || tolerance <= 0.0 || tolerance >= 1.0 {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    if matrix.as_slice().iter().any(|value| !value.is_finite()) {
        return Err(LinearAlgebraError::NonFiniteInput);
    }
    Ok(())
}

#[cfg(test)]
#[path = "rank_analysis_tests.rs"]
mod tests;
