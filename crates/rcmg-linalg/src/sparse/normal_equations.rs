//! 稀疏 Jacobian 的加权正规矩阵装配与结构保持变换。

use alloc::{collections::BTreeMap, vec::Vec};

use super::CsrMatrix;
use crate::LinearAlgebraError;

/// 直接从 CSR Jacobian 装配 `J^T W J`，不创建中间稠密矩阵。
pub fn assemble_weighted_sparse_gram(
    jacobian: &CsrMatrix,
    row_weights: &[f64],
    drop_tolerance: f64,
) -> Result<CsrMatrix, LinearAlgebraError> {
    if row_weights.len() != jacobian.rows()
        || row_weights
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
        || !drop_tolerance.is_finite()
        || drop_tolerance < 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    let dimension = jacobian.columns();
    let mut rows = alloc::vec![BTreeMap::<usize, f64>::new(); dimension];
    for (row, weight) in row_weights.iter().copied().enumerate() {
        if weight == 0.0 {
            continue;
        }
        let range = jacobian.row_offsets()[row]..jacobian.row_offsets()[row + 1];
        for left in range.clone() {
            let target_row = jacobian.column_indices()[left];
            let left_value = jacobian.values()[left];
            for right in range.clone() {
                let target_column = jacobian.column_indices()[right];
                *rows[target_row].entry(target_column).or_insert(0.0) +=
                    weight * left_value * jacobian.values()[right];
            }
        }
    }
    build_csr(rows, dimension, drop_tolerance)
}

/// 对称缩放 `D A D`，保持输入稀疏模式。
pub fn scale_sparse_symmetric(
    matrix: &CsrMatrix,
    scales: &[f64],
) -> Result<CsrMatrix, LinearAlgebraError> {
    if matrix.rows() != matrix.columns()
        || scales.len() != matrix.rows()
        || scales
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    let values = (0..matrix.rows())
        .flat_map(|row| {
            (matrix.row_offsets()[row]..matrix.row_offsets()[row + 1]).map(move |entry| {
                matrix.values()[entry] * scales[row] * scales[matrix.column_indices()[entry]]
            })
        })
        .collect();
    CsrMatrix::new(
        matrix.rows(),
        matrix.columns(),
        matrix.row_offsets().to_vec(),
        matrix.column_indices().to_vec(),
        values,
    )
    .map_err(|_| LinearAlgebraError::InvalidOptions)
}

/// 添加逐变量对角移位，供正则化和 LM 阻尼共享。
pub fn shift_sparse_diagonal(
    matrix: &CsrMatrix,
    diagonal_shift: &[f64],
) -> Result<CsrMatrix, LinearAlgebraError> {
    if matrix.rows() != matrix.columns()
        || diagonal_shift.len() != matrix.rows()
        || diagonal_shift
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    let mut rows = alloc::vec![BTreeMap::<usize, f64>::new(); matrix.rows()];
    for row in 0..matrix.rows() {
        for entry in matrix.row_offsets()[row]..matrix.row_offsets()[row + 1] {
            rows[row].insert(matrix.column_indices()[entry], matrix.values()[entry]);
        }
        *rows[row].entry(row).or_insert(0.0) += diagonal_shift[row];
    }
    build_csr(rows, matrix.columns(), 0.0)
}

fn build_csr(
    rows: Vec<BTreeMap<usize, f64>>,
    columns: usize,
    drop_tolerance: f64,
) -> Result<CsrMatrix, LinearAlgebraError> {
    let mut offsets = Vec::with_capacity(rows.len() + 1);
    let mut indices = Vec::new();
    let mut values = Vec::new();
    offsets.push(0);
    for row in rows {
        for (column, value) in row {
            if value.abs() > drop_tolerance {
                indices.push(column);
                values.push(value);
            }
        }
        offsets.push(values.len());
    }
    CsrMatrix::new(offsets.len() - 1, columns, offsets, indices, values)
        .map_err(|_| LinearAlgebraError::InvalidOptions)
}
