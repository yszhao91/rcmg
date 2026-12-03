//! 面向约束 Jacobian 的运行时块 CSR 存储。

use alloc::vec::Vec;

use super::SparseMatrixError;
use crate::{DenseVector, LinearAlgebraError};

/// 固定块尺寸、行主序块值的压缩块行矩阵。
#[derive(Debug, Clone, PartialEq)]
pub struct BlockCsrMatrix {
    block_rows: usize,
    block_columns: usize,
    block_size: usize,
    row_offsets: Vec<usize>,
    column_indices: Vec<usize>,
    values: Vec<f64>,
}

impl BlockCsrMatrix {
    /// 从规范化块 CSR 数组构造矩阵。
    pub fn new(
        block_rows: usize,
        block_columns: usize,
        block_size: usize,
        row_offsets: Vec<usize>,
        column_indices: Vec<usize>,
        values: Vec<f64>,
    ) -> Result<Self, SparseMatrixError> {
        let block_area = block_size
            .checked_mul(block_size)
            .ok_or(SparseMatrixError::InvalidStructure)?;
        if block_size == 0
            || row_offsets.len() != block_rows + 1
            || row_offsets.first().copied() != Some(0)
            || row_offsets.last().copied() != Some(column_indices.len())
            || row_offsets.windows(2).any(|pair| pair[0] > pair[1])
            || values.len() != column_indices.len().saturating_mul(block_area)
            || values.iter().any(|value| !value.is_finite())
        {
            return Err(SparseMatrixError::InvalidStructure);
        }
        for range in row_offsets.windows(2) {
            let indices = &column_indices[range[0]..range[1]];
            if indices.iter().any(|column| *column >= block_columns)
                || indices.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(SparseMatrixError::InvalidStructure);
            }
        }
        Ok(Self {
            block_rows,
            block_columns,
            block_size,
            row_offsets,
            column_indices,
            values,
        })
    }

    /// 返回标量行数。
    pub fn rows(&self) -> usize {
        self.block_rows * self.block_size
    }

    /// 返回标量列数。
    pub fn columns(&self) -> usize {
        self.block_columns * self.block_size
    }

    /// 返回每个方块的边长。
    pub fn block_size(&self) -> usize {
        self.block_size
    }

    /// 返回已存储块数量。
    pub fn nonzero_block_count(&self) -> usize {
        self.column_indices.len()
    }

    /// 返回块行偏移。
    pub fn row_offsets(&self) -> &[usize] {
        &self.row_offsets
    }

    /// 返回块列索引。
    pub fn column_indices(&self) -> &[usize] {
        &self.column_indices
    }

    /// 返回连续的行主序块值。
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// 计算块稀疏矩阵与标量向量的乘积。
    pub fn multiply_vector(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if vector.len() != self.columns() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut result = alloc::vec![0.0; self.rows()];
        let block_area = self.block_size * self.block_size;
        for block_row in 0..self.block_rows {
            for entry in self.row_offsets[block_row]..self.row_offsets[block_row + 1] {
                let block_column = self.column_indices[entry];
                let block_offset = entry * block_area;
                for local_row in 0..self.block_size {
                    let target = block_row * self.block_size + local_row;
                    for local_column in 0..self.block_size {
                        let source = block_column * self.block_size + local_column;
                        result[target] += self.values
                            [block_offset + local_row * self.block_size + local_column]
                            * vector[source];
                    }
                }
            }
        }
        DenseVector::new(result)
    }
}
