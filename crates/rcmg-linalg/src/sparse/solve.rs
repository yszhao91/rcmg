//! 稀疏线性系统的统一策略入口。

mod iterative;
use crate::{DenseVector, LinearAlgebraError};
use iterative::{residual_norm, solve_iterative};

use super::{
    CsrMatrix, IterativeSolveOptions, SparseLdlt, SparseLdltOptions, SparsePreconditionerMethod,
    SparseSymbolicAnalysis, analyze_sparse_symmetric_pattern,
};

/// 一次上层数值求解生命周期内可复用的稀疏符号工作区。
#[derive(Debug, Clone, Default)]
pub struct SparseSolveWorkspace {
    symbolic: Option<SparseSymbolicAnalysis>,
    symbolic_analysis_count: usize,
    symbolic_reuse_count: usize,
}

impl SparseSolveWorkspace {
    /// 已执行的符号分析次数。
    pub fn symbolic_analysis_count(&self) -> usize {
        self.symbolic_analysis_count
    }

    /// 固定稀疏模式成功复用符号分析的次数。
    pub fn symbolic_reuse_count(&self) -> usize {
        self.symbolic_reuse_count
    }

    fn symbolic_for(
        &mut self,
        matrix: &CsrMatrix,
        options: SparseLdltOptions,
    ) -> Result<&SparseSymbolicAnalysis, LinearAlgebraError> {
        let reusable = self.symbolic.as_ref().is_some_and(|symbolic| {
            symbolic.ordering() == options.ordering && symbolic.matches_pattern(matrix)
        });
        if reusable {
            self.symbolic_reuse_count += 1;
        } else {
            self.symbolic = Some(analyze_sparse_symmetric_pattern(matrix, options.ordering)?);
            self.symbolic_analysis_count += 1;
        }
        self.symbolic
            .as_ref()
            .ok_or(LinearAlgebraError::InvalidOptions)
    }
}

/// 调用方声明的矩阵数学性质。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparseSystemKind {
    /// 对称正定系统。
    SymmetricPositiveDefinite,
    /// 对称不定或正则化 KKT 系统。
    SymmetricIndefinite,
    /// 一般非对称系统。
    General,
}

/// 稀疏求解方法；`Automatic` 是业务层默认入口。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SparseSolveMethod {
    #[default]
    Automatic,
    Ldlt,
    ConjugateGradient,
    BiCgStab,
    Gmres,
}

/// 自动策略选择原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparseSelectionReason {
    ExplicitOverride,
    SmallOrFilledSymmetricSystem,
    LargePositiveDefiniteSystem,
    LargeGeneralSystem,
    DirectFactorizationFallback,
}

/// 稀疏统一求解参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SparseSolveOptions {
    pub method: SparseSolveMethod,
    pub direct_dimension_limit: usize,
    pub direct_density_threshold: f64,
    pub gmres_restart_length: usize,
    pub preconditioner: SparsePreconditionerMethod,
    pub preconditioner_tolerance: f64,
    pub preconditioner_diagonal_shift: f64,
    pub iterative: IterativeSolveOptions,
    pub ldlt: SparseLdltOptions,
}

impl Default for SparseSolveOptions {
    fn default() -> Self {
        Self {
            method: SparseSolveMethod::Automatic,
            direct_dimension_limit: 2_048,
            direct_density_threshold: 0.08,
            gmres_restart_length: 32,
            preconditioner: SparsePreconditionerMethod::Automatic,
            preconditioner_tolerance: 1.0e-14,
            preconditioner_diagonal_shift: 1.0e-12,
            iterative: IterativeSolveOptions::default(),
            ldlt: SparseLdltOptions::default(),
        }
    }
}

/// 与具体算法无关的稀疏求解报告。
#[derive(Debug, Clone, PartialEq)]
pub struct SparseSolveReport {
    pub solution: DenseVector,
    pub method: SparseSolveMethod,
    pub reason: SparseSelectionReason,
    pub iterations: usize,
    pub residual_norm: f64,
    pub rank: Option<usize>,
    pub condition_estimate: Option<f64>,
    pub regularized_pivots: usize,
}

/// 使用统一策略求解 CSR 方阵；迭代未收敛或递推退化返回 NoConvergence。
pub fn solve_sparse_system(
    matrix: &CsrMatrix,
    right_hand_side: &DenseVector,
    kind: SparseSystemKind,
    options: SparseSolveOptions,
) -> Result<SparseSolveReport, LinearAlgebraError> {
    let mut workspace = SparseSolveWorkspace::default();
    solve_sparse_system_with_workspace(matrix, right_hand_side, kind, options, &mut workspace)
}

/// 使用显式工作区求解 CSR 方阵，固定模式下复用排序和符号分析。
pub fn solve_sparse_system_with_workspace(
    matrix: &CsrMatrix,
    right_hand_side: &DenseVector,
    kind: SparseSystemKind,
    options: SparseSolveOptions,
    workspace: &mut SparseSolveWorkspace,
) -> Result<SparseSolveReport, LinearAlgebraError> {
    validate(matrix, right_hand_side, options)?;
    let (method, reason) = select(matrix, kind, options);
    match method {
        SparseSolveMethod::Ldlt => {
            match solve_ldlt(matrix, right_hand_side, options.ldlt, reason, workspace) {
                Ok(report) => Ok(report),
                Err(LinearAlgebraError::Singular { .. })
                    if options.method == SparseSolveMethod::Automatic =>
                {
                    solve_iterative(
                        matrix,
                        right_hand_side,
                        SparseSolveMethod::Gmres,
                        options,
                        SparseSelectionReason::DirectFactorizationFallback,
                    )
                }
                Err(error) => Err(error),
            }
        }
        selected => solve_iterative(matrix, right_hand_side, selected, options, reason),
    }
}

fn select(
    matrix: &CsrMatrix,
    kind: SparseSystemKind,
    options: SparseSolveOptions,
) -> (SparseSolveMethod, SparseSelectionReason) {
    if options.method != SparseSolveMethod::Automatic {
        return (options.method, SparseSelectionReason::ExplicitOverride);
    }
    let slots = matrix.rows().saturating_mul(matrix.columns()).max(1);
    let density = matrix.nonzero_count() as f64 / slots as f64;
    if kind != SparseSystemKind::General
        && (matrix.rows() <= options.direct_dimension_limit
            || density >= options.direct_density_threshold)
    {
        return (
            SparseSolveMethod::Ldlt,
            SparseSelectionReason::SmallOrFilledSymmetricSystem,
        );
    }
    match kind {
        SparseSystemKind::SymmetricPositiveDefinite => (
            SparseSolveMethod::ConjugateGradient,
            SparseSelectionReason::LargePositiveDefiniteSystem,
        ),
        SparseSystemKind::SymmetricIndefinite | SparseSystemKind::General => (
            SparseSolveMethod::Gmres,
            SparseSelectionReason::LargeGeneralSystem,
        ),
    }
}

fn solve_ldlt(
    matrix: &CsrMatrix,
    rhs: &DenseVector,
    options: SparseLdltOptions,
    reason: SparseSelectionReason,
    workspace: &mut SparseSolveWorkspace,
) -> Result<SparseSolveReport, LinearAlgebraError> {
    let symbolic = workspace.symbolic_for(matrix, options)?;
    let factor = SparseLdlt::decompose_with_symbolic(matrix, symbolic, options)?;
    let solution = factor.solve(rhs)?;
    let residual_norm = residual_norm(matrix, rhs, &solution)?;
    Ok(SparseSolveReport {
        solution,
        method: SparseSolveMethod::Ldlt,
        reason,
        iterations: 1,
        residual_norm,
        rank: Some(factor.report().rank),
        condition_estimate: Some(factor.report().condition_estimate),
        regularized_pivots: factor.report().regularized_pivots,
    })
}

fn validate(
    matrix: &CsrMatrix,
    rhs: &DenseVector,
    options: SparseSolveOptions,
) -> Result<(), LinearAlgebraError> {
    if matrix.rows() != matrix.columns() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    if rhs.len() != matrix.rows() {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if options.direct_dimension_limit == 0
        || options.gmres_restart_length == 0
        || !options.direct_density_threshold.is_finite()
        || !(0.0..=1.0).contains(&options.direct_density_threshold)
        || !options.preconditioner_tolerance.is_finite()
        || options.preconditioner_tolerance <= 0.0
        || !options.preconditioner_diagonal_shift.is_finite()
        || options.preconditioner_diagonal_shift < 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}
