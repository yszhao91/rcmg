//! 稀疏迭代求解器的统一预条件模块。

use alloc::{collections::BTreeMap, vec::Vec};

use super::{CsrMatrix, IdentityPreconditioner, JacobiPreconditioner, Preconditioner};
use crate::{DenseVector, LinearAlgebraError};

/// 统一入口支持的预条件策略。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SparsePreconditionerMethod {
    /// SPD 系统优先 IC(0)，一般系统优先 ILU(0)，失败时安全退化。
    #[default]
    Automatic,
    Identity,
    Jacobi,
    IncompleteCholesky0,
    Ilu0,
}

/// 不产生额外填充的 IC(0) 预条件器。
#[derive(Debug, Clone, PartialEq)]
pub struct IncompleteCholesky0 {
    lower_rows: Vec<Vec<(usize, f64)>>,
    lower_columns: Vec<Vec<(usize, f64)>>,
    diagonal: Vec<f64>,
}

impl IncompleteCholesky0 {
    /// 按输入下三角稀疏模式构造 IC(0)。完整对称 CSR 也可直接使用。
    pub fn from_csr(
        matrix: &CsrMatrix,
        tolerance: f64,
        diagonal_shift: f64,
    ) -> Result<Self, LinearAlgebraError> {
        validate(matrix, tolerance, diagonal_shift)?;
        let dimension = matrix.rows();
        let mut source = alloc::vec![BTreeMap::<usize, f64>::new(); dimension];
        for (row, source_row) in source.iter_mut().enumerate() {
            for entry in matrix.row_offsets()[row]..matrix.row_offsets()[row + 1] {
                let column = matrix.column_indices()[entry];
                if column <= row {
                    source_row.insert(column, matrix.values()[entry]);
                }
            }
        }
        let mut lower = alloc::vec![BTreeMap::<usize, f64>::new(); dimension];
        let mut diagonal: Vec<f64> = alloc::vec![0.0; dimension];
        for row in 0..dimension {
            let columns: Vec<_> = source[row]
                .keys()
                .copied()
                .filter(|column| *column < row)
                .collect();
            for column in columns {
                let mut value = source[row].get(&column).copied().unwrap_or(0.0);
                for (&index, &left) in lower[row].range(..column) {
                    if let Some(right) = lower[column].get(&index) {
                        value -= left * right;
                    }
                }
                if diagonal[column].abs() <= tolerance {
                    return Err(LinearAlgebraError::Singular { rank: column });
                }
                lower[row].insert(column, value / diagonal[column]);
            }
            let square_sum: f64 = lower[row].values().map(|value| value * value).sum();
            let pivot = source[row].get(&row).copied().unwrap_or(0.0) + diagonal_shift - square_sum;
            if pivot <= tolerance {
                return Err(LinearAlgebraError::NotPositiveDefinite { leading_minor: row });
            }
            diagonal[row] = pivot.sqrt();
        }
        let lower_rows: Vec<Vec<(usize, f64)>> = lower
            .iter()
            .map(|row| {
                row.iter()
                    .map(|(column, value)| (*column, *value))
                    .collect()
            })
            .collect();
        let mut lower_columns: Vec<Vec<(usize, f64)>> = alloc::vec![Vec::new(); dimension];
        for (row, entries) in lower_rows.iter().enumerate() {
            for &(column, value) in entries {
                lower_columns[column].push((row, value));
            }
        }
        Ok(Self {
            lower_rows,
            lower_columns,
            diagonal,
        })
    }
}

impl Preconditioner for IncompleteCholesky0 {
    fn apply(&self, residual: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if residual.len() != self.diagonal.len() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut work = residual.as_slice().to_vec();
        for row in 0..work.len() {
            let correction: f64 = self.lower_rows[row]
                .iter()
                .map(|(column, value)| value * work[*column])
                .sum();
            work[row] = (work[row] - correction) / self.diagonal[row];
        }
        for column in (0..work.len()).rev() {
            let correction: f64 = self.lower_columns[column]
                .iter()
                .map(|(row, value)| value * work[*row])
                .sum();
            work[column] = (work[column] - correction) / self.diagonal[column];
        }
        DenseVector::new(work)
    }
}

/// 保持输入稀疏模式的 ILU(0) 预条件器。
#[derive(Debug, Clone, PartialEq)]
pub struct Ilu0Preconditioner {
    lower_rows: Vec<Vec<(usize, f64)>>,
    upper_rows: Vec<Vec<(usize, f64)>>,
}

impl Ilu0Preconditioner {
    /// 从一般方阵构造 ILU(0)，不引入结构填充。
    pub fn from_csr(
        matrix: &CsrMatrix,
        tolerance: f64,
        diagonal_shift: f64,
    ) -> Result<Self, LinearAlgebraError> {
        validate(matrix, tolerance, diagonal_shift)?;
        let dimension = matrix.rows();
        let mut rows = alloc::vec![BTreeMap::<usize, f64>::new(); dimension];
        for (row, entries) in rows.iter_mut().enumerate() {
            for entry in matrix.row_offsets()[row]..matrix.row_offsets()[row + 1] {
                entries.insert(matrix.column_indices()[entry], matrix.values()[entry]);
            }
            *entries.entry(row).or_insert(0.0) += diagonal_shift;
        }
        for row in 0..dimension {
            let lower_columns: Vec<_> = rows[row]
                .keys()
                .copied()
                .filter(|column| *column < row)
                .collect();
            for column in lower_columns {
                let pivot = rows[column].get(&column).copied().unwrap_or(0.0);
                if pivot.abs() <= tolerance {
                    return Err(LinearAlgebraError::Singular { rank: column });
                }
                let factor = rows[row].get(&column).copied().unwrap_or(0.0) / pivot;
                rows[row].insert(column, factor);
                let updates: Vec<_> = rows[column]
                    .range((column + 1)..)
                    .map(|(index, value)| (*index, *value))
                    .collect();
                for (index, value) in updates {
                    if let Some(target) = rows[row].get_mut(&index) {
                        *target -= factor * value;
                    }
                }
            }
            if rows[row].get(&row).copied().unwrap_or(0.0).abs() <= tolerance {
                return Err(LinearAlgebraError::Singular { rank: row });
            }
        }
        let lower_rows = rows
            .iter()
            .map(|entries| {
                entries
                    .range(..)
                    .filter(|(column, _)| **column < rows.len())
                    .map(|(column, value)| (*column, *value))
                    .collect::<Vec<_>>()
            })
            .enumerate()
            .map(|(row, entries)| {
                entries
                    .into_iter()
                    .filter(|(column, _)| *column < row)
                    .collect()
            })
            .collect();
        let upper_rows = rows
            .iter()
            .enumerate()
            .map(|(row, entries)| {
                entries
                    .range(row..)
                    .map(|(column, value)| (*column, *value))
                    .collect()
            })
            .collect();
        Ok(Self {
            lower_rows,
            upper_rows,
        })
    }
}

impl Preconditioner for Ilu0Preconditioner {
    fn apply(&self, residual: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if residual.len() != self.lower_rows.len() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut work = residual.as_slice().to_vec();
        for row in 0..work.len() {
            let correction: f64 = self.lower_rows[row]
                .iter()
                .map(|(column, value)| value * work[*column])
                .sum();
            work[row] -= correction;
        }
        for row in (0..work.len()).rev() {
            let mut diagonal = None;
            let mut correction = 0.0;
            for &(column, value) in &self.upper_rows[row] {
                if column == row {
                    diagonal = Some(value);
                } else {
                    correction += value * work[column];
                }
            }
            work[row] = (work[row] - correction)
                / diagonal.ok_or(LinearAlgebraError::Singular { rank: row })?;
        }
        DenseVector::new(work)
    }
}

/// 可由统一求解器持有的预条件器类型擦除。
#[derive(Debug, Clone, PartialEq)]
pub enum SparsePreconditioner {
    Identity(IdentityPreconditioner),
    Jacobi(JacobiPreconditioner),
    IncompleteCholesky0(IncompleteCholesky0),
    Ilu0(Ilu0Preconditioner),
}

impl Preconditioner for SparsePreconditioner {
    fn apply(&self, residual: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        match self {
            Self::Identity(value) => value.apply(residual),
            Self::Jacobi(value) => value.apply(residual),
            Self::IncompleteCholesky0(value) => value.apply(residual),
            Self::Ilu0(value) => value.apply(residual),
        }
    }
}

/// 构造预条件器；自动模式按 IC(0)、ILU(0)、Jacobi、恒等顺序安全退化。
pub fn build_sparse_preconditioner(
    matrix: &CsrMatrix,
    method: SparsePreconditionerMethod,
    positive_definite: bool,
    tolerance: f64,
    diagonal_shift: f64,
) -> Result<SparsePreconditioner, LinearAlgebraError> {
    match method {
        SparsePreconditionerMethod::Identity => {
            Ok(SparsePreconditioner::Identity(IdentityPreconditioner))
        }
        SparsePreconditionerMethod::Jacobi => {
            JacobiPreconditioner::from_csr(matrix, tolerance).map(SparsePreconditioner::Jacobi)
        }
        SparsePreconditionerMethod::IncompleteCholesky0 => {
            IncompleteCholesky0::from_csr(matrix, tolerance, diagonal_shift)
                .map(SparsePreconditioner::IncompleteCholesky0)
        }
        SparsePreconditionerMethod::Ilu0 => {
            Ilu0Preconditioner::from_csr(matrix, tolerance, diagonal_shift)
                .map(SparsePreconditioner::Ilu0)
        }
        SparsePreconditionerMethod::Automatic => {
            let advanced = if positive_definite {
                IncompleteCholesky0::from_csr(matrix, tolerance, diagonal_shift)
                    .map(SparsePreconditioner::IncompleteCholesky0)
            } else {
                Ilu0Preconditioner::from_csr(matrix, tolerance, diagonal_shift)
                    .map(SparsePreconditioner::Ilu0)
            };
            advanced
                .or_else(|_| {
                    JacobiPreconditioner::from_csr(matrix, tolerance)
                        .map(SparsePreconditioner::Jacobi)
                })
                .or(Ok(SparsePreconditioner::Identity(IdentityPreconditioner)))
        }
    }
}

fn validate(matrix: &CsrMatrix, tolerance: f64, shift: f64) -> Result<(), LinearAlgebraError> {
    if matrix.rows() != matrix.columns() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    if !tolerance.is_finite() || tolerance <= 0.0 || !shift.is_finite() || shift < 0.0 {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}
