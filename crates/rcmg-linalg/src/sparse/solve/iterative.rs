//! 统一稀疏入口的迭代适配与真实残差验收；未收敛不发布解。
use super::{SparseSelectionReason, SparseSolveMethod, SparseSolveOptions, SparseSolveReport};
use crate::sparse::iterative::target_norm;
use crate::sparse::{
    CsrMatrix, IterativeTermination, build_sparse_preconditioner, solve_bicgstab,
    solve_conjugate_gradient, solve_gmres,
};
use crate::{DenseVector, LinearAlgebraError};

pub(super) fn solve_iterative(
    matrix: &CsrMatrix,
    rhs: &DenseVector,
    method: SparseSolveMethod,
    options: SparseSolveOptions,
    reason: SparseSelectionReason,
) -> Result<SparseSolveReport, LinearAlgebraError> {
    let preconditioner = build_sparse_preconditioner(
        matrix,
        options.preconditioner,
        method == SparseSolveMethod::ConjugateGradient,
        options.preconditioner_tolerance,
        options.preconditioner_diagonal_shift,
    )?;
    let report = match method {
        SparseSolveMethod::ConjugateGradient => {
            solve_conjugate_gradient(matrix, rhs, None, &preconditioner, options.iterative)?
        }
        SparseSolveMethod::BiCgStab => {
            solve_bicgstab(matrix, rhs, None, &preconditioner, options.iterative)?
        }
        SparseSolveMethod::Gmres => solve_gmres(
            matrix,
            rhs,
            None,
            &preconditioner,
            options.gmres_restart_length,
            options.iterative,
        )?,
        _ => return Err(LinearAlgebraError::InvalidOptions),
    };
    // 统一入口的成功合同要求收敛；需要近似候选的调用方使用底层显式报告。
    if report.termination != IterativeTermination::Converged {
        return Err(LinearAlgebraError::NoConvergence);
    }
    let residual_norm = residual_norm(matrix, rhs, &report.solution)?;
    if residual_norm > target_norm(rhs, options.iterative)? {
        return Err(LinearAlgebraError::NoConvergence);
    }
    Ok(SparseSolveReport {
        solution: report.solution,
        method,
        reason,
        iterations: report.iterations,
        residual_norm,
        rank: None,
        condition_estimate: None,
        regularized_pivots: 0,
    })
}

pub(super) fn residual_norm(
    matrix: &CsrMatrix,
    rhs: &DenseVector,
    solution: &DenseVector,
) -> Result<f64, LinearAlgebraError> {
    let applied = matrix.multiply_vector(solution)?;
    let norm = rcmg_core::reduction::norm(
        rhs.as_slice()
            .iter()
            .zip(applied.as_slice())
            .map(|(left, right)| left - right),
    );
    if norm.is_finite() {
        Ok(norm)
    } else {
        Err(LinearAlgebraError::NumericalRange)
    }
}
