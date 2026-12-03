//! 独立实体块的可变块 Schur 补求解。

use alloc::{collections::BTreeMap, vec::Vec};

use super::{
    SparseSolveOptions, SparseSolveReport, SparseSolveWorkspace, SparseSystemKind,
    VariableBlockCsrMatrix, VariableBlockEliminationOptions, VariableBlockEliminationPlan,
    analyze_variable_block_elimination, solve_sparse_system_with_workspace,
};
use crate::{DenseCholesky, DenseMatrix, DenseVector, LinearAlgebraError};

/// 可变块 Schur 补的数值与结构参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VariableBlockSchurOptions {
    pub elimination: VariableBlockEliminationOptions,
    pub local_regularization: f64,
    pub factor_tolerance: f64,
    pub reduced_solver: SparseSolveOptions,
}

impl Default for VariableBlockSchurOptions {
    fn default() -> Self {
        Self {
            elimination: VariableBlockEliminationOptions::default(),
            local_regularization: 1.0e-12,
            factor_tolerance: 1.0e-14,
            reduced_solver: SparseSolveOptions::default(),
        }
    }
}

/// 实体级 Schur 求解的完整诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct VariableBlockSchurReport {
    pub solution: DenseVector,
    pub plan: VariableBlockEliminationPlan,
    pub reduced_dimension: usize,
    pub reduced_nonzero_blocks: usize,
    pub residual_norm: f64,
    pub reduced_solve: Option<SparseSolveReport>,
}

struct LocalFactor {
    old_block: usize,
    factor: DenseCholesky,
    couplings: Vec<(usize, DenseMatrix)>,
}

/// 分析实体耦合图、形成 Schur 补、求解约化系统并回代局部块。
pub fn solve_variable_block_schur(
    matrix: &VariableBlockCsrMatrix,
    rhs: &DenseVector,
    options: VariableBlockSchurOptions,
) -> Result<VariableBlockSchurReport, LinearAlgebraError> {
    validate(matrix, rhs, options)?;
    let plan = analyze_variable_block_elimination(matrix, options.elimination)?;
    let mut workspace = SparseSolveWorkspace::default();
    solve_variable_block_schur_with_plan(matrix, rhs, options, &plan, &mut workspace)
}

/// 使用已缓存的块消元计划和稀疏工作区执行数值 Schur 求解。
pub fn solve_variable_block_schur_with_plan(
    matrix: &VariableBlockCsrMatrix,
    rhs: &DenseVector,
    options: VariableBlockSchurOptions,
    plan: &VariableBlockEliminationPlan,
    workspace: &mut SparseSolveWorkspace,
) -> Result<VariableBlockSchurReport, LinearAlgebraError> {
    validate(matrix, rhs, options)?;
    let block_count = matrix.row_block_count();
    let mut retained_index = alloc::vec![None; block_count];
    for (new, old) in plan.retained_blocks().iter().copied().enumerate() {
        retained_index[old] = Some(new);
    }
    let retained_partitions = retained_partitions(matrix, plan.retained_blocks());
    let mut reduced_blocks = retained_matrix(matrix, &retained_index, plan.retained_blocks().len());
    let mut reduced_rhs = DenseVector::new(
        plan.retained_blocks()
            .iter()
            .flat_map(|block| rhs.as_slice()[scalar_range(matrix, *block)].iter().copied())
            .collect(),
    )?;
    let mut local_factors = Vec::with_capacity(plan.eliminated_blocks().len());
    for old_block in plan.eliminated_blocks().iter().copied() {
        let dimension = block_dimension(matrix, old_block);
        let mut diagonal = DenseMatrix::new(
            dimension,
            dimension,
            block(matrix, old_block, old_block)
                .ok_or(LinearAlgebraError::Singular { rank: 0 })?
                .to_vec(),
        )?;
        for index in 0..dimension {
            diagonal[(index, index)] += options.local_regularization;
        }
        let factor = DenseCholesky::decompose(&diagonal, options.factor_tolerance)?;
        let local_rhs = DenseVector::new(rhs.as_slice()[scalar_range(matrix, old_block)].to_vec())?;
        let inverse_rhs = factor.solve(&local_rhs)?;
        let couplings = retained_couplings(matrix, old_block, &retained_index)?;
        let inverse_couplings = couplings
            .iter()
            .map(|(retained, coupling)| {
                solve_columns(&factor, coupling).map(|inverse| (*retained, inverse))
            })
            .collect::<Result<Vec<_>, _>>()?;
        apply_rhs_correction(
            &mut reduced_rhs,
            &retained_partitions,
            &couplings,
            &inverse_rhs,
        );
        apply_matrix_correction(&mut reduced_blocks, &couplings, &inverse_couplings);
        local_factors.push(LocalFactor {
            old_block,
            factor,
            couplings,
        });
    }
    let reduced = build_reduced(retained_partitions.clone(), reduced_blocks)?;
    let (retained_solution, reduced_solve) = if reduced.rows() == 0 {
        (DenseVector::new(Vec::new())?, None)
    } else {
        let scalar = reduced
            .to_csr_preserving_blocks()
            .map_err(|_| LinearAlgebraError::InvalidOptions)?;
        let report = solve_sparse_system_with_workspace(
            &scalar,
            &reduced_rhs,
            SparseSystemKind::SymmetricPositiveDefinite,
            options.reduced_solver,
            workspace,
        )?;
        (report.solution.clone(), Some(report))
    };
    let solution = back_substitute(
        matrix,
        rhs,
        plan,
        &retained_partitions,
        &retained_solution,
        &local_factors,
    )?;
    let applied = matrix.multiply_vector(&solution)?;
    let residual_norm = applied
        .as_slice()
        .iter()
        .zip(rhs.as_slice())
        .map(|(left, right)| (left - right).powi(2))
        .sum::<f64>()
        .sqrt();
    Ok(VariableBlockSchurReport {
        solution,
        plan: plan.clone(),
        reduced_dimension: reduced.rows(),
        reduced_nonzero_blocks: reduced.nonzero_block_count(),
        residual_norm,
        reduced_solve,
    })
}

fn validate(
    matrix: &VariableBlockCsrMatrix,
    rhs: &DenseVector,
    options: VariableBlockSchurOptions,
) -> Result<(), LinearAlgebraError> {
    if matrix.rows() != matrix.columns() || matrix.row_partitions() != matrix.column_partitions() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    if rhs.len() != matrix.rows() {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if !options.local_regularization.is_finite()
        || options.local_regularization < 0.0
        || !options.factor_tolerance.is_finite()
        || options.factor_tolerance <= 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}

fn block_dimension(matrix: &VariableBlockCsrMatrix, block: usize) -> usize {
    matrix.row_partitions()[block + 1] - matrix.row_partitions()[block]
}

fn scalar_range(matrix: &VariableBlockCsrMatrix, block: usize) -> core::ops::Range<usize> {
    matrix.row_partitions()[block]..matrix.row_partitions()[block + 1]
}

fn block(matrix: &VariableBlockCsrMatrix, row: usize, column: usize) -> Option<&[f64]> {
    let range = matrix.block_row_offsets()[row]..matrix.block_row_offsets()[row + 1];
    let local = matrix.block_column_indices()[range.clone()]
        .binary_search(&column)
        .ok()?;
    let entry = range.start + local;
    Some(
        &matrix.values()
            [matrix.block_value_offsets()[entry]..matrix.block_value_offsets()[entry + 1]],
    )
}

fn retained_partitions(matrix: &VariableBlockCsrMatrix, retained: &[usize]) -> Vec<usize> {
    let mut result = Vec::with_capacity(retained.len() + 1);
    result.push(0);
    for block in retained {
        result.push(result.last().copied().unwrap_or(0) + block_dimension(matrix, *block));
    }
    result
}

fn retained_matrix(
    matrix: &VariableBlockCsrMatrix,
    retained_index: &[Option<usize>],
    retained_count: usize,
) -> Vec<BTreeMap<usize, Vec<f64>>> {
    let mut result = alloc::vec![BTreeMap::new(); retained_count];
    for old_row in 0..matrix.row_block_count() {
        let Some(new_row) = retained_index[old_row] else {
            continue;
        };
        for entry in matrix.block_row_offsets()[old_row]..matrix.block_row_offsets()[old_row + 1] {
            let old_column = matrix.block_column_indices()[entry];
            if let Some(new_column) = retained_index[old_column] {
                result[new_row].insert(
                    new_column,
                    matrix.values()[matrix.block_value_offsets()[entry]
                        ..matrix.block_value_offsets()[entry + 1]]
                        .to_vec(),
                );
            }
        }
    }
    result
}

fn retained_couplings(
    matrix: &VariableBlockCsrMatrix,
    eliminated: usize,
    retained_index: &[Option<usize>],
) -> Result<Vec<(usize, DenseMatrix)>, LinearAlgebraError> {
    let rows = block_dimension(matrix, eliminated);
    let mut result = Vec::new();
    for entry in matrix.block_row_offsets()[eliminated]..matrix.block_row_offsets()[eliminated + 1]
    {
        let old_column = matrix.block_column_indices()[entry];
        let Some(new_column) = retained_index[old_column] else {
            continue;
        };
        let columns = block_dimension(matrix, old_column);
        result.push((
            new_column,
            DenseMatrix::new(
                rows,
                columns,
                matrix.values()
                    [matrix.block_value_offsets()[entry]..matrix.block_value_offsets()[entry + 1]]
                    .to_vec(),
            )?,
        ));
    }
    Ok(result)
}

fn solve_columns(
    factor: &DenseCholesky,
    matrix: &DenseMatrix,
) -> Result<DenseMatrix, LinearAlgebraError> {
    let mut result = DenseMatrix::zeros(matrix.rows(), matrix.columns());
    for column in 0..matrix.columns() {
        let rhs = DenseVector::new(
            (0..matrix.rows())
                .map(|row| matrix[(row, column)])
                .collect(),
        )?;
        let solved = factor.solve(&rhs)?;
        for row in 0..matrix.rows() {
            result[(row, column)] = solved[row];
        }
    }
    Ok(result)
}

fn apply_rhs_correction(
    rhs: &mut DenseVector,
    partitions: &[usize],
    couplings: &[(usize, DenseMatrix)],
    inverse_rhs: &DenseVector,
) {
    for (retained, coupling) in couplings {
        for column in 0..coupling.columns() {
            let correction = (0..coupling.rows())
                .map(|row| coupling[(row, column)] * inverse_rhs[row])
                .sum::<f64>();
            rhs[partitions[*retained] + column] -= correction;
        }
    }
}

fn apply_matrix_correction(
    matrix: &mut [BTreeMap<usize, Vec<f64>>],
    couplings: &[(usize, DenseMatrix)],
    inverse: &[(usize, DenseMatrix)],
) {
    for (left_index, left) in couplings {
        for (right_index, right_inverse) in inverse {
            let target = matrix[*left_index]
                .entry(*right_index)
                .or_insert_with(|| alloc::vec![0.0; left.columns() * right_inverse.columns()]);
            for row in 0..left.columns() {
                for column in 0..right_inverse.columns() {
                    let correction = (0..left.rows())
                        .map(|inner| left[(inner, row)] * right_inverse[(inner, column)])
                        .sum::<f64>();
                    target[row * right_inverse.columns() + column] -= correction;
                }
            }
        }
    }
}

fn build_reduced(
    partitions: Vec<usize>,
    rows: Vec<BTreeMap<usize, Vec<f64>>>,
) -> Result<VariableBlockCsrMatrix, LinearAlgebraError> {
    let mut row_offsets = Vec::with_capacity(rows.len() + 1);
    let mut column_indices = Vec::new();
    let mut value_offsets = Vec::new();
    let mut values = Vec::new();
    row_offsets.push(0);
    value_offsets.push(0);
    for row in rows {
        for (column, block) in row {
            column_indices.push(column);
            values.extend(block);
            value_offsets.push(values.len());
        }
        row_offsets.push(column_indices.len());
    }
    VariableBlockCsrMatrix::new(
        partitions.clone(),
        partitions,
        row_offsets,
        column_indices,
        value_offsets,
        values,
    )
    .map_err(|_| LinearAlgebraError::InvalidOptions)
}

fn back_substitute(
    matrix: &VariableBlockCsrMatrix,
    rhs: &DenseVector,
    plan: &VariableBlockEliminationPlan,
    retained_partitions: &[usize],
    retained_solution: &DenseVector,
    local_factors: &[LocalFactor],
) -> Result<DenseVector, LinearAlgebraError> {
    let mut solution = alloc::vec![0.0; matrix.rows()];
    for (new, old) in plan.retained_blocks().iter().copied().enumerate() {
        solution[scalar_range(matrix, old)].copy_from_slice(
            &retained_solution.as_slice()[retained_partitions[new]..retained_partitions[new + 1]],
        );
    }
    for local in local_factors {
        let mut local_rhs =
            DenseVector::new(rhs.as_slice()[scalar_range(matrix, local.old_block)].to_vec())?;
        for (retained, coupling) in &local.couplings {
            let range = retained_partitions[*retained]..retained_partitions[*retained + 1];
            for row in 0..coupling.rows() {
                local_rhs[row] -= (0..coupling.columns())
                    .map(|column| coupling[(row, column)] * retained_solution[range.start + column])
                    .sum::<f64>();
            }
        }
        let solved = local.factor.solve(&local_rhs)?;
        solution[scalar_range(matrix, local.old_block)].copy_from_slice(solved.as_slice());
    }
    DenseVector::new(solution)
}
