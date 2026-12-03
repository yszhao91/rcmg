//! 压缩行格式稀疏矩阵。

use alloc::vec::Vec;

use super::{CscMatrix, SparseMatrixError};
use crate::{DenseMatrix, DenseVector};

/// 规范化的压缩行格式动态稀疏矩阵。
#[derive(Debug, Clone, PartialEq)]
pub struct CsrMatrix {
    rows: usize,
    columns: usize,
    row_offsets: Vec<usize>,
    column_indices: Vec<usize>,
    values: Vec<f64>,
}

impl CsrMatrix {
    /// 从 CSR 数组构造矩阵，并验证偏移、索引顺序和有限性。
    pub fn new(
        rows: usize,
        columns: usize,
        row_offsets: Vec<usize>,
        column_indices: Vec<usize>,
        values: Vec<f64>,
    ) -> Result<Self, SparseMatrixError> {
        if row_offsets.len() != rows + 1
            || column_indices.len() != values.len()
            || row_offsets.first().copied() != Some(0)
            || row_offsets.last().copied() != Some(values.len())
            || row_offsets.windows(2).any(|pair| pair[0] > pair[1])
            || values.iter().any(|value| !value.is_finite())
        {
            return Err(SparseMatrixError::InvalidStructure);
        }
        for range in row_offsets.windows(2) {
            let indices = &column_indices[range[0]..range[1]];
            if indices.iter().any(|column| *column >= columns)
                || indices.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(SparseMatrixError::InvalidStructure);
            }
        }
        Ok(Self {
            rows,
            columns,
            row_offsets,
            column_indices,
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

    /// 返回行偏移数组。
    pub fn row_offsets(&self) -> &[usize] {
        &self.row_offsets
    }

    /// 返回列索引数组。
    pub fn column_indices(&self) -> &[usize] {
        &self.column_indices
    }

    /// 返回非零值数组。
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// 计算矩阵向量乘积。
    pub fn multiply_vector(
        &self,
        vector: &DenseVector,
    ) -> Result<DenseVector, crate::LinearAlgebraError> {
        if self.columns != vector.len() {
            return Err(crate::LinearAlgebraError::DimensionMismatch);
        }
        DenseVector::new(
            (0..self.rows)
                .map(|row| {
                    let range = self.row_offsets[row]..self.row_offsets[row + 1];
                    range
                        .map(|index| self.values[index] * vector[self.column_indices[index]])
                        .sum()
                })
                .collect(),
        )
    }

    /// 返回指定对角元；未存储的对角元视为零。
    pub fn diagonal(&self, index: usize) -> Result<f64, SparseMatrixError> {
        if index >= self.rows.min(self.columns) {
            return Err(SparseMatrixError::IndexOutOfBounds);
        }
        let range = self.row_offsets[index]..self.row_offsets[index + 1];
        Ok(range
            .filter(|entry| self.column_indices[*entry] == index)
            .map(|entry| self.values[entry])
            .next()
            .unwrap_or(0.0))
    }

    /// 展开为动态稠密矩阵。
    pub fn to_dense(&self) -> Result<DenseMatrix, crate::LinearAlgebraError> {
        let mut data = alloc::vec![0.0; self.rows.saturating_mul(self.columns)];
        for row in 0..self.rows {
            for entry in self.row_offsets[row]..self.row_offsets[row + 1] {
                data[row * self.columns + self.column_indices[entry]] = self.values[entry];
            }
        }
        DenseMatrix::new(self.rows, self.columns, data)
    }

    /// 转换为 CSC，保持所有数值不变。
    pub fn to_csc(&self) -> Result<CscMatrix, SparseMatrixError> {
        let mut column_offsets = alloc::vec![0; self.columns + 1];
        for column in &self.column_indices {
            column_offsets[*column + 1] += 1;
        }
        for column in 0..self.columns {
            column_offsets[column + 1] += column_offsets[column];
        }
        let mut next = column_offsets.clone();
        let mut row_indices = alloc::vec![0; self.values.len()];
        let mut values = alloc::vec![0.0; self.values.len()];
        for row in 0..self.rows {
            for entry in self.row_offsets[row]..self.row_offsets[row + 1] {
                let column = self.column_indices[entry];
                let target = next[column];
                row_indices[target] = row;
                values[target] = self.values[entry];
                next[column] += 1;
            }
        }
        CscMatrix::new(self.rows, self.columns, column_offsets, row_indices, values)
    }
}
