//! 压缩列格式稀疏矩阵。

use alloc::vec::Vec;

use super::SparseMatrixError;

/// 规范化的压缩列格式动态稀疏矩阵。
#[derive(Debug, Clone, PartialEq)]
pub struct CscMatrix {
    rows: usize,
    columns: usize,
    column_offsets: Vec<usize>,
    row_indices: Vec<usize>,
    values: Vec<f64>,
}

impl CscMatrix {
    /// 从 CSC 数组构造矩阵，并验证偏移、索引顺序和有限性。
    pub fn new(
        rows: usize,
        columns: usize,
        column_offsets: Vec<usize>,
        row_indices: Vec<usize>,
        values: Vec<f64>,
    ) -> Result<Self, SparseMatrixError> {
        if column_offsets.len() != columns + 1
            || row_indices.len() != values.len()
            || column_offsets.first().copied() != Some(0)
            || column_offsets.last().copied() != Some(values.len())
            || column_offsets.windows(2).any(|pair| pair[0] > pair[1])
            || values.iter().any(|value| !value.is_finite())
        {
            return Err(SparseMatrixError::InvalidStructure);
        }
        for range in column_offsets.windows(2) {
            let indices = &row_indices[range[0]..range[1]];
            if indices.iter().any(|row| *row >= rows)
                || indices.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(SparseMatrixError::InvalidStructure);
            }
        }
        Ok(Self {
            rows,
            columns,
            column_offsets,
            row_indices,
            values,
        })
    }

    /// 返回行数。
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// 返回列数。
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// 返回非零元数量。
    pub fn nonzero_count(&self) -> usize {
        self.values.len()
    }

    /// 返回列偏移数组。
    pub fn column_offsets(&self) -> &[usize] {
        &self.column_offsets
    }

    /// 返回行索引数组。
    pub fn row_indices(&self) -> &[usize] {
        &self.row_indices
    }

    /// 返回非零值数组。
    pub fn values(&self) -> &[f64] {
        &self.values
    }
}
