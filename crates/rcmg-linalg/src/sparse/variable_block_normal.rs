//! 可变块 Jacobian 的加权正规矩阵直接装配。

use alloc::{collections::BTreeMap, vec::Vec};

use super::VariableBlockCsrMatrix;
use crate::LinearAlgebraError;

/// 按方程块直接装配 `J^T W J`，输出采用实体参数块分区。
pub fn assemble_weighted_variable_block_gram(
    jacobian: &VariableBlockCsrMatrix,
    row_weights: &[f64],
    block_drop_tolerance: f64,
) -> Result<VariableBlockCsrMatrix, LinearAlgebraError> {
    if row_weights.len() != jacobian.rows()
        || row_weights
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
        || !block_drop_tolerance.is_finite()
        || block_drop_tolerance < 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    let column_blocks = jacobian.column_block_count();
    let mut normal = alloc::vec![BTreeMap::<usize, Vec<f64>>::new(); column_blocks];
    for block_row in 0..jacobian.row_block_count() {
        let scalar_row_start = jacobian.row_partitions()[block_row];
        let scalar_row_count = jacobian.row_partitions()[block_row + 1] - scalar_row_start;
        let entries =
            jacobian.block_row_offsets()[block_row]..jacobian.block_row_offsets()[block_row + 1];
        for left_entry in entries.clone() {
            let left_column = jacobian.block_column_indices()[left_entry];
            let left_width = block_width(jacobian, left_column);
            let left = block_values(jacobian, left_entry);
            for right_entry in entries.clone() {
                let right_column = jacobian.block_column_indices()[right_entry];
                let right_width = block_width(jacobian, right_column);
                let right = block_values(jacobian, right_entry);
                let target = normal[left_column]
                    .entry(right_column)
                    .or_insert_with(|| alloc::vec![0.0; left_width * right_width]);
                accumulate_product(
                    target,
                    left,
                    right,
                    &row_weights[scalar_row_start..scalar_row_start + scalar_row_count],
                    scalar_row_count,
                    left_width,
                    right_width,
                );
            }
        }
    }
    let mut block_row_offsets = Vec::with_capacity(column_blocks + 1);
    let mut block_column_indices = Vec::new();
    let mut block_value_offsets = Vec::new();
    let mut values = Vec::new();
    block_row_offsets.push(0);
    block_value_offsets.push(0);
    for row in normal {
        for (column, block) in row {
            let keep = block_drop_tolerance == 0.0
                || block.iter().any(|value| value.abs() > block_drop_tolerance);
            if keep {
                block_column_indices.push(column);
                values.extend(block);
                block_value_offsets.push(values.len());
            }
        }
        block_row_offsets.push(block_column_indices.len());
    }
    VariableBlockCsrMatrix::new(
        jacobian.column_partitions().to_vec(),
        jacobian.column_partitions().to_vec(),
        block_row_offsets,
        block_column_indices,
        block_value_offsets,
        values,
    )
    .map_err(|_| LinearAlgebraError::InvalidOptions)
}

/// 对称缩放可变块矩阵 `D A D`，保持实体块模式。
pub fn scale_variable_block_symmetric(
    matrix: &VariableBlockCsrMatrix,
    scales: &[f64],
) -> Result<VariableBlockCsrMatrix, LinearAlgebraError> {
    if matrix.rows() != matrix.columns()
        || matrix.row_partitions() != matrix.column_partitions()
        || scales.len() != matrix.rows()
        || scales
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    let mut values = matrix.values().to_vec();
    for block_row in 0..matrix.row_block_count() {
        let scalar_row = matrix.row_partitions()[block_row];
        let row_size = matrix.row_partitions()[block_row + 1] - scalar_row;
        for entry in
            matrix.block_row_offsets()[block_row]..matrix.block_row_offsets()[block_row + 1]
        {
            let block_column = matrix.block_column_indices()[entry];
            let scalar_column = matrix.column_partitions()[block_column];
            let column_size = matrix.column_partitions()[block_column + 1] - scalar_column;
            let offset = matrix.block_value_offsets()[entry];
            for row in 0..row_size {
                for column in 0..column_size {
                    values[offset + row * column_size + column] *=
                        scales[scalar_row + row] * scales[scalar_column + column];
                }
            }
        }
    }
    VariableBlockCsrMatrix::new(
        matrix.row_partitions().to_vec(),
        matrix.column_partitions().to_vec(),
        matrix.block_row_offsets().to_vec(),
        matrix.block_column_indices().to_vec(),
        matrix.block_value_offsets().to_vec(),
        values,
    )
    .map_err(|_| LinearAlgebraError::InvalidOptions)
}

/// 添加逐标量对角移位，并在需要时创建缺失的实体对角块。
pub fn shift_variable_block_diagonal(
    matrix: &VariableBlockCsrMatrix,
    diagonal_shift: &[f64],
) -> Result<VariableBlockCsrMatrix, LinearAlgebraError> {
    if matrix.rows() != matrix.columns()
        || matrix.row_partitions() != matrix.column_partitions()
        || diagonal_shift.len() != matrix.rows()
        || diagonal_shift
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0)
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    let mut rows = alloc::vec![BTreeMap::<usize, Vec<f64>>::new(); matrix.row_block_count()];
    for (block_row, row) in rows.iter_mut().enumerate() {
        for entry in
            matrix.block_row_offsets()[block_row]..matrix.block_row_offsets()[block_row + 1]
        {
            row.insert(
                matrix.block_column_indices()[entry],
                block_values(matrix, entry).to_vec(),
            );
        }
        let size = matrix.row_partitions()[block_row + 1] - matrix.row_partitions()[block_row];
        let diagonal = row
            .entry(block_row)
            .or_insert_with(|| alloc::vec![0.0; size * size]);
        let scalar_start = matrix.row_partitions()[block_row];
        for local in 0..size {
            diagonal[local * size + local] += diagonal_shift[scalar_start + local];
        }
    }
    build_variable_matrix(matrix.row_partitions().to_vec(), rows)
}

fn block_width(matrix: &VariableBlockCsrMatrix, block_column: usize) -> usize {
    matrix.column_partitions()[block_column + 1] - matrix.column_partitions()[block_column]
}

fn block_values(matrix: &VariableBlockCsrMatrix, entry: usize) -> &[f64] {
    &matrix.values()[matrix.block_value_offsets()[entry]..matrix.block_value_offsets()[entry + 1]]
}

fn accumulate_product(
    target: &mut [f64],
    left: &[f64],
    right: &[f64],
    weights: &[f64],
    rows: usize,
    left_width: usize,
    right_width: usize,
) {
    for left_column in 0..left_width {
        for right_column in 0..right_width {
            let value = (0..rows)
                .map(|row| {
                    weights[row]
                        * left[row * left_width + left_column]
                        * right[row * right_width + right_column]
                })
                .sum::<f64>();
            target[left_column * right_width + right_column] += value;
        }
    }
}

fn build_variable_matrix(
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
