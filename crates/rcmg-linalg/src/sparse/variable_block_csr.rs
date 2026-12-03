//! 面向异构 CAD 自由度的可变尺寸块 CSR 存储。

use alloc::{collections::BTreeMap, vec::Vec};

use super::{CooMatrix, CsrMatrix, SparseMatrixError};
use crate::{DenseVector, LinearAlgebraError};

/// 行块和列块可分别采用不同尺寸的压缩块行矩阵。
#[derive(Debug, Clone, PartialEq)]
pub struct VariableBlockCsrMatrix {
    row_partitions: Vec<usize>,
    column_partitions: Vec<usize>,
    block_row_offsets: Vec<usize>,
    block_column_indices: Vec<usize>,
    block_value_offsets: Vec<usize>,
    values: Vec<f64>,
}

impl VariableBlockCsrMatrix {
    /// 从规范化可变块数组构造矩阵。
    pub fn new(
        row_partitions: Vec<usize>,
        column_partitions: Vec<usize>,
        block_row_offsets: Vec<usize>,
        block_column_indices: Vec<usize>,
        block_value_offsets: Vec<usize>,
        values: Vec<f64>,
    ) -> Result<Self, SparseMatrixError> {
        let row_blocks = row_partitions.len().saturating_sub(1);
        let column_blocks = column_partitions.len().saturating_sub(1);
        if !valid_partitions(&row_partitions)
            || !valid_partitions(&column_partitions)
            || block_row_offsets.len() != row_blocks + 1
            || block_row_offsets.first().copied() != Some(0)
            || block_row_offsets.last().copied() != Some(block_column_indices.len())
            || block_row_offsets.windows(2).any(|pair| pair[0] > pair[1])
            || block_value_offsets.len() != block_column_indices.len() + 1
            || block_value_offsets.first().copied() != Some(0)
            || block_value_offsets.last().copied() != Some(values.len())
            || values.iter().any(|value| !value.is_finite())
        {
            return Err(SparseMatrixError::InvalidStructure);
        }
        for block_row in 0..row_blocks {
            let range = block_row_offsets[block_row]..block_row_offsets[block_row + 1];
            let columns = &block_column_indices[range.clone()];
            if columns.iter().any(|column| *column >= column_blocks)
                || columns.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(SparseMatrixError::InvalidStructure);
            }
            let row_size = row_partitions[block_row + 1] - row_partitions[block_row];
            for entry in range {
                let column = block_column_indices[entry];
                let column_size = column_partitions[column + 1] - column_partitions[column];
                let expected = row_size
                    .checked_mul(column_size)
                    .ok_or(SparseMatrixError::InvalidStructure)?;
                if block_value_offsets[entry + 1] - block_value_offsets[entry] != expected {
                    return Err(SparseMatrixError::InvalidStructure);
                }
            }
        }
        Ok(Self {
            row_partitions,
            column_partitions,
            block_row_offsets,
            block_column_indices,
            block_value_offsets,
            values,
        })
    }

    /// 按给定标量分区将 CSR 转换为可变块 CSR。
    pub fn from_csr(
        matrix: &CsrMatrix,
        row_partitions: Vec<usize>,
        column_partitions: Vec<usize>,
    ) -> Result<Self, SparseMatrixError> {
        if row_partitions.last().copied() != Some(matrix.rows())
            || column_partitions.last().copied() != Some(matrix.columns())
            || !valid_partitions(&row_partitions)
            || !valid_partitions(&column_partitions)
        {
            return Err(SparseMatrixError::InvalidStructure);
        }
        let mut blocks = alloc::vec![BTreeMap::<usize, Vec<f64>>::new(); row_partitions.len() - 1];
        let mut block_row = 0;
        for row in 0..matrix.rows() {
            while row >= row_partitions[block_row + 1] {
                block_row += 1;
            }
            let local_row = row - row_partitions[block_row];
            let row_size = row_partitions[block_row + 1] - row_partitions[block_row];
            for entry in matrix.row_offsets()[row]..matrix.row_offsets()[row + 1] {
                let column = matrix.column_indices()[entry];
                let block_column = partition_index(&column_partitions, column);
                let column_size =
                    column_partitions[block_column + 1] - column_partitions[block_column];
                let local_column = column - column_partitions[block_column];
                let block = blocks[block_row]
                    .entry(block_column)
                    .or_insert_with(|| alloc::vec![0.0; row_size * column_size]);
                block[local_row * column_size + local_column] = matrix.values()[entry];
            }
        }
        let mut block_row_offsets = Vec::with_capacity(blocks.len() + 1);
        let mut block_column_indices = Vec::new();
        let mut block_value_offsets = Vec::new();
        let mut values = Vec::new();
        block_row_offsets.push(0);
        block_value_offsets.push(0);
        for row in blocks {
            for (column, block) in row {
                block_column_indices.push(column);
                values.extend(block);
                block_value_offsets.push(values.len());
            }
            block_row_offsets.push(block_column_indices.len());
        }
        Self::new(
            row_partitions,
            column_partitions,
            block_row_offsets,
            block_column_indices,
            block_value_offsets,
            values,
        )
    }

    /// 返回标量行数。
    pub fn rows(&self) -> usize {
        self.row_partitions.last().copied().unwrap_or(0)
    }
    /// 返回标量列数。
    pub fn columns(&self) -> usize {
        self.column_partitions.last().copied().unwrap_or(0)
    }
    /// 返回行块数量。
    pub fn row_block_count(&self) -> usize {
        self.row_partitions.len() - 1
    }
    /// 返回列块数量。
    pub fn column_block_count(&self) -> usize {
        self.column_partitions.len() - 1
    }
    /// 返回结构非零块数量。
    pub fn nonzero_block_count(&self) -> usize {
        self.block_column_indices.len()
    }
    /// 返回标量行分区的累积偏移。
    pub fn row_partitions(&self) -> &[usize] {
        &self.row_partitions
    }
    /// 返回标量列分区的累积偏移。
    pub fn column_partitions(&self) -> &[usize] {
        &self.column_partitions
    }
    /// 返回每个块行的非零块偏移。
    pub fn block_row_offsets(&self) -> &[usize] {
        &self.block_row_offsets
    }
    /// 返回每个非零块的块列索引。
    pub fn block_column_indices(&self) -> &[usize] {
        &self.block_column_indices
    }
    /// 返回每个非零块在连续值数组中的偏移。
    pub fn block_value_offsets(&self) -> &[usize] {
        &self.block_value_offsets
    }
    /// 返回按块连续存储的行主序数值。
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// 返回指定标量对角元；未存储的对角元视为零。
    pub fn diagonal(&self, scalar_index: usize) -> Result<f64, SparseMatrixError> {
        if self.row_partitions != self.column_partitions || scalar_index >= self.rows() {
            return Err(SparseMatrixError::IndexOutOfBounds);
        }
        let block = partition_index(&self.row_partitions, scalar_index);
        let range = self.block_row_offsets[block]..self.block_row_offsets[block + 1];
        let Ok(local_entry) = self.block_column_indices[range.clone()].binary_search(&block) else {
            return Ok(0.0);
        };
        let entry = range.start + local_entry;
        let local = scalar_index - self.row_partitions[block];
        let width = self.column_partitions[block + 1] - self.column_partitions[block];
        Ok(self.values[self.block_value_offsets[entry] + local * width + local])
    }

    /// 返回只包含尺寸、分区和非零块位置的稳定模式指纹。
    pub fn pattern_fingerprint(&self) -> u64 {
        const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
        const PRIME: u64 = 0x0000_0100_0000_01b3;
        let mut hash = OFFSET;
        for value in self
            .row_partitions
            .iter()
            .copied()
            .chain(self.column_partitions.iter().copied())
            .chain(self.block_row_offsets.iter().copied())
            .chain(self.block_column_indices.iter().copied())
        {
            for byte in value.to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(PRIME);
            }
        }
        hash
    }

    /// 计算可变块矩阵与标量向量的乘积。
    pub fn multiply_vector(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if vector.len() != self.columns() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut result = alloc::vec![0.0; self.rows()];
        for block_row in 0..self.row_block_count() {
            let row_start = self.row_partitions[block_row];
            let row_size = self.row_partitions[block_row + 1] - row_start;
            for entry in self.block_row_offsets[block_row]..self.block_row_offsets[block_row + 1] {
                let block_column = self.block_column_indices[entry];
                let column_start = self.column_partitions[block_column];
                let column_size = self.column_partitions[block_column + 1] - column_start;
                let values = &self.values
                    [self.block_value_offsets[entry]..self.block_value_offsets[entry + 1]];
                for local_row in 0..row_size {
                    for local_column in 0..column_size {
                        result[row_start + local_row] += values
                            [local_row * column_size + local_column]
                            * vector[column_start + local_column];
                    }
                }
            }
        }
        DenseVector::new(result)
    }

    /// 计算转置矩阵与标量向量的乘积。
    pub fn transpose_multiply_vector(
        &self,
        vector: &DenseVector,
    ) -> Result<DenseVector, LinearAlgebraError> {
        if vector.len() != self.rows() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut result = alloc::vec![0.0; self.columns()];
        for block_row in 0..self.row_block_count() {
            let row_start = self.row_partitions[block_row];
            let row_size = self.row_partitions[block_row + 1] - row_start;
            for entry in self.block_row_offsets[block_row]..self.block_row_offsets[block_row + 1] {
                let block_column = self.block_column_indices[entry];
                let column_start = self.column_partitions[block_column];
                let column_size = self.column_partitions[block_column + 1] - column_start;
                let values = &self.values
                    [self.block_value_offsets[entry]..self.block_value_offsets[entry + 1]];
                for local_row in 0..row_size {
                    for local_column in 0..column_size {
                        result[column_start + local_column] += values
                            [local_row * column_size + local_column]
                            * vector[row_start + local_row];
                    }
                }
            }
        }
        DenseVector::new(result)
    }

    /// 展开为标量 CSR，供通用稀疏分解后端消费。
    pub fn to_csr(&self, drop_tolerance: f64) -> Result<CsrMatrix, SparseMatrixError> {
        if !drop_tolerance.is_finite() || drop_tolerance < 0.0 {
            return Err(SparseMatrixError::InvalidTolerance);
        }
        let mut coo = CooMatrix::new(self.rows(), self.columns());
        for block_row in 0..self.row_block_count() {
            let row_start = self.row_partitions[block_row];
            let row_size = self.row_partitions[block_row + 1] - row_start;
            for entry in self.block_row_offsets[block_row]..self.block_row_offsets[block_row + 1] {
                let block_column = self.block_column_indices[entry];
                let column_start = self.column_partitions[block_column];
                let column_size = self.column_partitions[block_column + 1] - column_start;
                let values = &self.values
                    [self.block_value_offsets[entry]..self.block_value_offsets[entry + 1]];
                for local_row in 0..row_size {
                    for local_column in 0..column_size {
                        let value = values[local_row * column_size + local_column];
                        if value.abs() > drop_tolerance {
                            coo.push(row_start + local_row, column_start + local_column, value)?;
                        }
                    }
                }
            }
        }
        coo.to_csr(drop_tolerance)
    }

    /// 展开为标量 CSR，并保留每个非零块内的结构零。
    ///
    /// 该形式用于固定图拓扑下的符号分析复用，不应作为数值非零统计。
    pub fn to_csr_preserving_blocks(&self) -> Result<CsrMatrix, SparseMatrixError> {
        let mut row_offsets = Vec::with_capacity(self.rows() + 1);
        let mut column_indices = Vec::new();
        let mut values = Vec::new();
        row_offsets.push(0);
        for block_row in 0..self.row_block_count() {
            let row_size = self.row_partitions[block_row + 1] - self.row_partitions[block_row];
            for local_row in 0..row_size {
                for entry in
                    self.block_row_offsets[block_row]..self.block_row_offsets[block_row + 1]
                {
                    let block_column = self.block_column_indices[entry];
                    let column_start = self.column_partitions[block_column];
                    let column_size = self.column_partitions[block_column + 1] - column_start;
                    let block = &self.values
                        [self.block_value_offsets[entry]..self.block_value_offsets[entry + 1]];
                    for local_column in 0..column_size {
                        column_indices.push(column_start + local_column);
                        values.push(block[local_row * column_size + local_column]);
                    }
                }
                row_offsets.push(values.len());
            }
        }
        CsrMatrix::new(
            self.rows(),
            self.columns(),
            row_offsets,
            column_indices,
            values,
        )
    }
}

fn valid_partitions(partitions: &[usize]) -> bool {
    partitions.first().copied() == Some(0) && partitions.windows(2).all(|pair| pair[0] < pair[1])
}

fn partition_index(partitions: &[usize], scalar_index: usize) -> usize {
    partitions
        .partition_point(|offset| *offset <= scalar_index)
        .saturating_sub(1)
}
