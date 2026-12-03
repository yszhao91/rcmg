//! 可增量构建的坐标格式稀疏矩阵。

use alloc::vec::Vec;

use super::{CscMatrix, CsrMatrix, SparseMatrixError};

/// 一个稀疏矩阵条目。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SparseEntry {
    /// 行索引。
    pub row: usize,
    /// 列索引。
    pub column: usize,
    /// 数值。
    pub value: f64,
}

/// 坐标格式动态稀疏矩阵构建器。
#[derive(Debug, Clone, PartialEq)]
pub struct CooMatrix {
    rows: usize,
    columns: usize,
    entries: Vec<SparseEntry>,
}

impl CooMatrix {
    /// 创建指定尺寸的空坐标矩阵。
    pub fn new(rows: usize, columns: usize) -> Self {
        Self {
            rows,
            columns,
            entries: Vec::new(),
        }
    }

    /// 追加一个条目；重复坐标会在压缩时求和。
    pub fn push(&mut self, row: usize, column: usize, value: f64) -> Result<(), SparseMatrixError> {
        if row >= self.rows || column >= self.columns {
            return Err(SparseMatrixError::IndexOutOfBounds);
        }
        if !value.is_finite() {
            return Err(SparseMatrixError::NonFiniteValue);
        }
        self.entries.push(SparseEntry { row, column, value });
        Ok(())
    }

    /// 返回行数。
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// 返回列数。
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// 返回尚未规范化的条目。
    pub fn entries(&self) -> &[SparseEntry] {
        &self.entries
    }

    /// 合并重复项、删除近零项并转换为 CSR。
    pub fn to_csr(&self, drop_tolerance: f64) -> Result<CsrMatrix, SparseMatrixError> {
        if !drop_tolerance.is_finite() || drop_tolerance < 0.0 {
            return Err(SparseMatrixError::InvalidTolerance);
        }
        let mut entries = self.entries.clone();
        entries.sort_by_key(|entry| (entry.row, entry.column));
        let mut merged = Vec::<SparseEntry>::with_capacity(entries.len());
        for entry in entries {
            if let Some(previous) = merged.last_mut()
                && previous.row == entry.row
                && previous.column == entry.column
            {
                previous.value += entry.value;
            } else {
                merged.push(entry);
            }
        }
        merged.retain(|entry| entry.value.abs() > drop_tolerance);
        let mut row_offsets = alloc::vec![0; self.rows + 1];
        for entry in &merged {
            row_offsets[entry.row + 1] += 1;
        }
        for row in 0..self.rows {
            row_offsets[row + 1] += row_offsets[row];
        }
        CsrMatrix::new(
            self.rows,
            self.columns,
            row_offsets,
            merged.iter().map(|entry| entry.column).collect(),
            merged.iter().map(|entry| entry.value).collect(),
        )
    }

    /// 合并重复项、删除近零项并转换为 CSC。
    pub fn to_csc(&self, drop_tolerance: f64) -> Result<CscMatrix, SparseMatrixError> {
        self.to_csr(drop_tolerance)?.to_csc()
    }
}
