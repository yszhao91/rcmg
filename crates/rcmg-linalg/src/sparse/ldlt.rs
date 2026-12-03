//! 带符号排序的稀疏对称 LDLᵀ 分解。

use alloc::{collections::BTreeMap, vec::Vec};

use super::{
    CscMatrix, CsrMatrix, SparseOrdering, SparseSymbolicAnalysis, analyze_sparse_symmetric_pattern,
};
use crate::{DenseVector, LinearAlgebraError};

/// 输入矩阵采用的对称存储约定。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SymmetricStorage {
    /// 同时存储上下三角，并验证二者数值一致。
    #[default]
    Full,
    /// 只读取下三角。
    Lower,
    /// 只读取上三角。
    Upper,
}

/// 稀疏 LDLᵀ 数值分解参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SparseLdltOptions {
    /// 对称性验证的相对误差阈值。
    pub symmetry_tolerance: f64,
    /// 判定主元退化的绝对阈值。
    pub pivot_tolerance: f64,
    /// 删除分解中近零填充项的阈值。
    pub drop_tolerance: f64,
    /// 退化主元使用的静态对角正则量，零表示禁止正则化。
    pub diagonal_regularization: f64,
    /// 符号排序策略。
    pub ordering: SparseOrdering,
    /// 输入对称存储约定。
    pub storage: SymmetricStorage,
}

impl Default for SparseLdltOptions {
    fn default() -> Self {
        Self {
            symmetry_tolerance: 1.0e-10,
            pivot_tolerance: 1.0e-12,
            drop_tolerance: 1.0e-15,
            diagonal_regularization: 0.0,
            ordering: SparseOrdering::MinimumDegree,
            storage: SymmetricStorage::Full,
        }
    }
}

/// 稀疏 LDLᵀ 的结构与数值诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct SparseLdltReport {
    /// 数值秩。
    pub rank: usize,
    /// `D` 绝对值的最大最小比估计。
    pub condition_estimate: f64,
    /// 数值分解新增的非零项数量。
    pub numerical_fill: usize,
    /// 符号排序估计的新增边数。
    pub estimated_fill: usize,
    /// 经过静态正则化的主元数量。
    pub regularized_pivots: usize,
}

/// 可复用的稀疏对称 LDLᵀ 分解。
#[derive(Debug, Clone, PartialEq)]
pub struct SparseLdlt {
    lower: CscMatrix,
    diagonal: DenseVector,
    permutation: Vec<usize>,
    report: SparseLdltReport,
}

impl SparseLdlt {
    /// 执行符号排序和数值分解。
    pub fn decompose(
        matrix: &CsrMatrix,
        options: SparseLdltOptions,
    ) -> Result<Self, LinearAlgebraError> {
        let symbolic = analyze_sparse_symmetric_pattern(matrix, options.ordering)?;
        Self::decompose_with_symbolic(matrix, &symbolic, options)
    }

    /// 使用已缓存的符号分析执行数值分解。
    pub fn decompose_with_symbolic(
        matrix: &CsrMatrix,
        symbolic: &SparseSymbolicAnalysis,
        options: SparseLdltOptions,
    ) -> Result<Self, LinearAlgebraError> {
        validate_options(matrix, options)?;
        if symbolic.ordering() != options.ordering || !symbolic.matches_pattern(matrix) {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        let source = symmetric_lower(matrix, options)?;
        let dimension = matrix.rows();
        let mut permuted = alloc::vec![BTreeMap::<usize, f64>::new(); dimension];
        for (&(old_row, old_column), &value) in &source {
            let mut row = symbolic.inverse_permutation()[old_row];
            let mut column = symbolic.inverse_permutation()[old_column];
            if row < column {
                core::mem::swap(&mut row, &mut column);
            }
            permuted[row].insert(column, value);
        }
        let (lower_rows, diagonal, regularized) = factorize(&permuted, options)?;
        let original_lower = source.keys().filter(|(row, column)| row > column).count();
        let factor_lower: usize = lower_rows.iter().map(BTreeMap::len).sum();
        let absolute: Vec<_> = diagonal.iter().map(|value| value.abs()).collect();
        let minimum = absolute.iter().copied().fold(f64::INFINITY, f64::min);
        let maximum = absolute.iter().copied().fold(0.0_f64, f64::max);
        let report = SparseLdltReport {
            rank: dimension,
            condition_estimate: if minimum > 0.0 {
                maximum / minimum
            } else {
                f64::INFINITY
            },
            numerical_fill: factor_lower.saturating_sub(original_lower),
            estimated_fill: symbolic.estimated_fill(),
            regularized_pivots: regularized,
        };
        Ok(Self {
            lower: lower_to_csc(&lower_rows)?,
            diagonal: DenseVector::new(diagonal)?,
            permutation: symbolic.permutation().to_vec(),
            report,
        })
    }

    /// 使用已有分解求解一个右端向量。
    pub fn solve(&self, right_hand_side: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        let dimension = self.permutation.len();
        if right_hand_side.len() != dimension {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut work: Vec<_> = self
            .permutation
            .iter()
            .map(|old| right_hand_side[*old])
            .collect();
        for column in 0..dimension {
            let value = work[column];
            for entry in
                self.lower.column_offsets()[column]..self.lower.column_offsets()[column + 1]
            {
                work[self.lower.row_indices()[entry]] -= self.lower.values()[entry] * value;
            }
        }
        for (value, diagonal) in work.iter_mut().zip(self.diagonal.as_slice()) {
            *value /= diagonal;
        }
        for column in (0..dimension).rev() {
            for entry in
                self.lower.column_offsets()[column]..self.lower.column_offsets()[column + 1]
            {
                work[column] -= self.lower.values()[entry] * work[self.lower.row_indices()[entry]];
            }
        }
        let mut solution = alloc::vec![0.0; dimension];
        for (new, old) in self.permutation.iter().copied().enumerate() {
            solution[old] = work[new];
        }
        DenseVector::new(solution)
    }

    /// 返回只读分解报告。
    pub fn report(&self) -> &SparseLdltReport {
        &self.report
    }

    /// 返回 `D` 对角。
    pub fn diagonal(&self) -> &DenseVector {
        &self.diagonal
    }

    /// 返回单位下三角因子的严格下三角 CSC 存储。
    pub fn lower_factor(&self) -> &CscMatrix {
        &self.lower
    }

    /// 返回新索引到旧索引的对称置换。
    pub fn permutation(&self) -> &[usize] {
        &self.permutation
    }
}

fn validate_options(
    matrix: &CsrMatrix,
    options: SparseLdltOptions,
) -> Result<(), LinearAlgebraError> {
    if matrix.rows() != matrix.columns() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    if !options.symmetry_tolerance.is_finite()
        || options.symmetry_tolerance < 0.0
        || !options.pivot_tolerance.is_finite()
        || options.pivot_tolerance <= 0.0
        || !options.drop_tolerance.is_finite()
        || options.drop_tolerance < 0.0
        || !options.diagonal_regularization.is_finite()
        || options.diagonal_regularization < 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}

fn symmetric_lower(
    matrix: &CsrMatrix,
    options: SparseLdltOptions,
) -> Result<BTreeMap<(usize, usize), f64>, LinearAlgebraError> {
    let mut entries = BTreeMap::new();
    for row in 0..matrix.rows() {
        for entry in matrix.row_offsets()[row]..matrix.row_offsets()[row + 1] {
            entries.insert(
                (row, matrix.column_indices()[entry]),
                matrix.values()[entry],
            );
        }
    }
    if options.storage == SymmetricStorage::Full {
        for (&(row, column), &value) in &entries {
            let reverse = entries.get(&(column, row)).copied().unwrap_or(0.0);
            let scale = 1.0_f64.max(value.abs()).max(reverse.abs());
            if (value - reverse).abs() > options.symmetry_tolerance * scale {
                return Err(LinearAlgebraError::NotSymmetric);
            }
        }
    }
    let mut lower = BTreeMap::new();
    for (&(row, column), &value) in &entries {
        let selected = match options.storage {
            SymmetricStorage::Full | SymmetricStorage::Lower => row >= column,
            SymmetricStorage::Upper => row <= column,
        };
        if selected {
            lower.insert((row.max(column), row.min(column)), value);
        }
    }
    Ok(lower)
}

type SparseLowerFactor = Vec<BTreeMap<usize, f64>>;
type SparseFactorization = (SparseLowerFactor, Vec<f64>, usize);

fn factorize(
    matrix: &[BTreeMap<usize, f64>],
    options: SparseLdltOptions,
) -> Result<SparseFactorization, LinearAlgebraError> {
    let dimension = matrix.len();
    let mut lower = alloc::vec![BTreeMap::<usize, f64>::new(); dimension];
    let mut diagonal = alloc::vec![0.0; dimension];
    let mut regularized = 0;
    for column in 0..dimension {
        let correction: f64 = lower[column]
            .iter()
            .map(|(index, value)| value * value * diagonal[*index])
            .sum();
        let mut pivot = matrix[column].get(&column).copied().unwrap_or(0.0) - correction;
        if pivot.abs() <= options.pivot_tolerance {
            if options.diagonal_regularization <= options.pivot_tolerance {
                return Err(LinearAlgebraError::Singular { rank: column });
            }
            pivot = if pivot.is_sign_negative() {
                -options.diagonal_regularization
            } else {
                options.diagonal_regularization
            };
            regularized += 1;
        }
        diagonal[column] = pivot;
        for row in (column + 1)..dimension {
            let mut value = matrix[row].get(&column).copied().unwrap_or(0.0);
            for (&index, &left) in lower[row].range(..column) {
                if let Some(right) = lower[column].get(&index) {
                    value -= left * right * diagonal[index];
                }
            }
            value /= pivot;
            if value.abs() > options.drop_tolerance {
                lower[row].insert(column, value);
            }
        }
    }
    Ok((lower, diagonal, regularized))
}

fn lower_to_csc(rows: &[BTreeMap<usize, f64>]) -> Result<CscMatrix, LinearAlgebraError> {
    let dimension = rows.len();
    let mut columns = alloc::vec![Vec::<(usize, f64)>::new(); dimension];
    for (row, entries) in rows.iter().enumerate() {
        for (&column, &value) in entries {
            columns[column].push((row, value));
        }
    }
    let mut offsets = Vec::with_capacity(dimension + 1);
    let mut indices = Vec::new();
    let mut values = Vec::new();
    offsets.push(0);
    for column in columns {
        for (row, value) in column {
            indices.push(row);
            values.push(value);
        }
        offsets.push(values.len());
    }
    CscMatrix::new(dimension, dimension, offsets, indices, values)
        .map_err(|_| LinearAlgebraError::InvalidOptions)
}
