//! 最小二乘策略共享的稠密/稀疏正规方程表示。

use alloc::vec::Vec;
use rcmg_linalg::{
    CooMatrix, CsrMatrix, DenseMatrix, DenseQr, DenseVector, LinearAlgebraError, SparseLdlt,
    SparseLdltOptions, SparseSolveOptions, SparseSolveWorkspace, SparseSystemKind,
    VariableBlockCsrMatrix, VariableBlockEliminationOptions, VariableBlockEliminationPlan,
    VariableBlockSchurOptions, analyze_variable_block_elimination, scale_sparse_symmetric,
    scale_variable_block_symmetric, shift_sparse_diagonal, shift_variable_block_diagonal,
    solve_sparse_system_with_workspace, solve_variable_block_schur_with_plan,
};

use super::linear::{matrix_vector, solve};

pub(crate) enum NormalEquationMatrix {
    Dense(Vec<Vec<f64>>),
    Sparse(CsrMatrix),
    VariableBlock(VariableBlockCsrMatrix),
}

#[derive(Default)]
pub(crate) struct NormalEquationWorkspace {
    sparse: SparseSolveWorkspace,
    block_plan: Option<(u64, VariableBlockEliminationPlan)>,
    block_plan_analysis_count: usize,
    block_plan_reuse_count: usize,
    block_schur_solve_count: usize,
    block_schur_fallback_count: usize,
}

impl NormalEquationWorkspace {
    pub(crate) fn symbolic_analysis_count(&self) -> usize {
        self.sparse.symbolic_analysis_count()
    }

    pub(crate) fn symbolic_reuse_count(&self) -> usize {
        self.sparse.symbolic_reuse_count()
    }

    pub(crate) fn block_plan_analysis_count(&self) -> usize {
        self.block_plan_analysis_count
    }
    pub(crate) fn block_plan_reuse_count(&self) -> usize {
        self.block_plan_reuse_count
    }
    pub(crate) fn block_schur_solve_count(&self) -> usize {
        self.block_schur_solve_count
    }
    pub(crate) fn block_schur_fallback_count(&self) -> usize {
        self.block_schur_fallback_count
    }

    fn plan_for(
        &mut self,
        matrix: &VariableBlockCsrMatrix,
    ) -> Option<VariableBlockEliminationPlan> {
        let fingerprint = matrix.pattern_fingerprint();
        if let Some((cached, plan)) = &self.block_plan
            && *cached == fingerprint
        {
            self.block_plan_reuse_count += 1;
            return Some(plan.clone());
        }
        let plan =
            analyze_variable_block_elimination(matrix, VariableBlockEliminationOptions::default())
                .ok()?;
        self.block_plan = Some((fingerprint, plan.clone()));
        self.block_plan_analysis_count += 1;
        Some(plan)
    }
}

impl NormalEquationMatrix {
    pub(crate) fn dimension(&self) -> usize {
        match self {
            Self::Dense(value) => value.len(),
            Self::Sparse(value) => value.rows(),
            Self::VariableBlock(value) => value.rows(),
        }
    }

    pub(crate) fn diagonal(&self, index: usize) -> f64 {
        match self {
            Self::Dense(value) => value
                .get(index)
                .and_then(|row| row.get(index))
                .copied()
                .unwrap_or(0.0),
            Self::Sparse(value) => value.diagonal(index).unwrap_or(0.0),
            Self::VariableBlock(value) => value.diagonal(index).unwrap_or(0.0),
        }
    }

    pub(crate) fn scaled(&self, scales: &[f64]) -> Option<Self> {
        match self {
            Self::Dense(value) => Some(Self::Dense(
                value
                    .iter()
                    .enumerate()
                    .map(|(row, entries)| {
                        entries
                            .iter()
                            .enumerate()
                            .map(|(column, entry)| entry * scales[row] * scales[column])
                            .collect()
                    })
                    .collect(),
            )),
            Self::Sparse(value) => scale_sparse_symmetric(value, scales).ok().map(Self::Sparse),
            Self::VariableBlock(value) => scale_variable_block_symmetric(value, scales)
                .ok()
                .map(Self::VariableBlock),
        }
    }

    /// 在已缩放的 Gauss-Newton 矩阵上加入逐残差二阶项。
    ///
    /// 返回的矩阵表示 `D(JᵀWJ + Σᵢ weighted_residualᵢ Hᵢ)D`。
    /// 二阶项可能引入原变量块模式之外的非零元，因此块矩阵会提升为 CSR。
    pub(crate) fn with_residual_hessians(
        &self,
        residual_hessians: &[CsrMatrix],
        weighted_residual: &[f64],
        scales: &[f64],
    ) -> Option<Self> {
        let dimension = self.dimension();
        if scales.len() != dimension
            || residual_hessians.len() != weighted_residual.len()
            || scales.iter().any(|value| !value.is_finite())
            || weighted_residual.iter().any(|value| !value.is_finite())
            || residual_hessians
                .iter()
                .any(|matrix| matrix.rows() != dimension || matrix.columns() != dimension)
        {
            return None;
        }
        if let Self::Dense(base) = self {
            let mut result = base.clone();
            for (coefficient, hessian) in weighted_residual.iter().zip(residual_hessians) {
                for row in 0..dimension {
                    let range = hessian.row_offsets()[row]..hessian.row_offsets()[row + 1];
                    for entry in range {
                        let column = hessian.column_indices()[entry];
                        result[row][column] +=
                            coefficient * scales[row] * hessian.values()[entry] * scales[column];
                    }
                }
            }
            return Some(Self::Dense(result));
        }

        let base = match self {
            Self::Sparse(matrix) => matrix.clone(),
            Self::VariableBlock(matrix) => matrix.to_csr_preserving_blocks().ok()?,
            Self::Dense(_) => unreachable!(),
        };
        let mut entries = CooMatrix::new(dimension, dimension);
        append_csr(&mut entries, &base, 1.0, None)?;
        for (coefficient, hessian) in weighted_residual.iter().zip(residual_hessians) {
            append_csr(&mut entries, hessian, *coefficient, Some(scales))?;
        }
        entries.to_csr(0.0).ok().map(Self::Sparse)
    }

    pub(crate) fn multiply(&self, vector: &[f64]) -> Option<Vec<f64>> {
        match self {
            Self::Dense(value) => Some(matrix_vector(value, vector)),
            Self::Sparse(value) => DenseVector::new(vector.to_vec())
                .ok()
                .and_then(|vector| value.multiply_vector(&vector).ok())
                .map(DenseVector::into_values),
            Self::VariableBlock(value) => DenseVector::new(vector.to_vec())
                .ok()
                .and_then(|vector| value.multiply_vector(&vector).ok())
                .map(DenseVector::into_values),
        }
    }

    pub(crate) fn solve_shifted(
        &self,
        rhs: &[f64],
        diagonal_shift: &[f64],
        workspace: &mut NormalEquationWorkspace,
    ) -> Option<Vec<f64>> {
        self.solve_shifted_with_kind(
            rhs,
            diagonal_shift,
            SparseSystemKind::SymmetricPositiveDefinite,
            true,
            workspace,
        )
    }

    fn solve_shifted_with_kind(
        &self,
        rhs: &[f64],
        diagonal_shift: &[f64],
        system_kind: SparseSystemKind,
        allow_block_schur: bool,
        workspace: &mut NormalEquationWorkspace,
    ) -> Option<Vec<f64>> {
        match self {
            Self::Dense(value) => {
                let mut system = value.clone();
                for (index, shift) in diagonal_shift.iter().copied().enumerate() {
                    system[index][index] += shift;
                }
                solve(system, rhs.to_vec())
            }
            Self::Sparse(value) => {
                let system = shift_sparse_diagonal(value, diagonal_shift).ok()?;
                let rhs = DenseVector::new(rhs.to_vec()).ok()?;
                solve_sparse_system_with_workspace(
                    &system,
                    &rhs,
                    system_kind,
                    SparseSolveOptions::default(),
                    &mut workspace.sparse,
                )
                .ok()
                .map(|report| report.solution.into_values())
            }
            Self::VariableBlock(value) => {
                let system = shift_variable_block_diagonal(value, diagonal_shift).ok()?;
                let rhs = DenseVector::new(rhs.to_vec()).ok()?;
                if allow_block_schur
                    && let Some(plan) = workspace.plan_for(&system)
                    && plan.is_effective()
                {
                    match solve_variable_block_schur_with_plan(
                        &system,
                        &rhs,
                        VariableBlockSchurOptions::default(),
                        &plan,
                        &mut workspace.sparse,
                    ) {
                        Ok(report) => {
                            workspace.block_schur_solve_count += 1;
                            return Some(report.solution.into_values());
                        }
                        Err(_) => workspace.block_schur_fallback_count += 1,
                    }
                }
                let scalar = system.to_csr_preserving_blocks().ok()?;
                solve_sparse_system_with_workspace(
                    &scalar,
                    &rhs,
                    system_kind,
                    SparseSolveOptions::default(),
                    &mut workspace.sparse,
                )
                .ok()
                .map(|report| report.solution.into_values())
            }
        }
    }

    pub(crate) fn parameter_scales(&self, regularization: f64) -> Vec<f64> {
        (0..self.dimension())
            .map(|index| {
                1.0 / self
                    .diagonal(index)
                    .abs()
                    .max(regularization.max(1.0e-24))
                    .sqrt()
            })
            .map(|value| value.clamp(1.0e-12, 1.0e12))
            .collect()
    }

    pub(crate) fn diagnostic(&self, tolerance: f64) -> (usize, f64) {
        match self {
            Self::Dense(value) => DenseMatrix::from_rows(value)
                .ok()
                .and_then(|matrix| DenseQr::decompose(&matrix, tolerance.max(f64::EPSILON)).ok())
                .map_or((0, f64::INFINITY), |factor| {
                    (factor.rank(), factor.diagonal_condition_estimate())
                }),
            Self::Sparse(value) => match SparseLdlt::decompose(value, SparseLdltOptions::default())
            {
                Ok(factor) => (factor.report().rank, factor.report().condition_estimate),
                Err(LinearAlgebraError::Singular { rank }) => (rank, f64::INFINITY),
                Err(_) => (0, f64::INFINITY),
            },
            Self::VariableBlock(value) => {
                value
                    .to_csr_preserving_blocks()
                    .ok()
                    .map_or((0, f64::INFINITY), |matrix| {
                        match SparseLdlt::decompose(&matrix, SparseLdltOptions::default()) {
                            Ok(factor) => {
                                (factor.report().rank, factor.report().condition_estimate)
                            }
                            Err(LinearAlgebraError::Singular { rank }) => (rank, f64::INFINITY),
                            Err(_) => (0, f64::INFINITY),
                        }
                    })
            }
        }
    }

    /// 求解可能非正定的对称 Newton 系统。
    pub(crate) fn solve_shifted_indefinite(
        &self,
        right_hand_side: &[f64],
        diagonal_shift: &[f64],
        workspace: &mut NormalEquationWorkspace,
    ) -> Option<Vec<f64>> {
        self.solve_shifted_with_kind(
            right_hand_side,
            diagonal_shift,
            SparseSystemKind::SymmetricIndefinite,
            false,
            workspace,
        )
    }
}

fn append_csr(
    target: &mut CooMatrix,
    source: &CsrMatrix,
    coefficient: f64,
    scales: Option<&[f64]>,
) -> Option<()> {
    for row in 0..source.rows() {
        let range = source.row_offsets()[row]..source.row_offsets()[row + 1];
        for entry in range {
            let column = source.column_indices()[entry];
            let scale = scales.map_or(1.0, |values| values[row] * values[column]);
            target
                .push(row, column, coefficient * source.values()[entry] * scale)
                .ok()?;
        }
    }
    Some(())
}
