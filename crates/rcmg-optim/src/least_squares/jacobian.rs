//! 稠密与 CSR 稀疏 Jacobian 的统一运算合同。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_linalg::{
    CooMatrix, CsrMatrix, DenseMatrix, DenseVector, SparseMatrixError, VariableBlockCsrMatrix,
    assemble_weighted_sparse_gram, assemble_weighted_variable_block_gram,
};

use super::linear::{gradient, normal_matrix};

/// 最小二乘核心所需的 Jacobian 运算。
pub trait JacobianMatrix {
    /// 返回残差行数。
    fn rows(&self) -> usize;
    /// 返回参数列数。
    fn columns(&self) -> usize;
    /// 返回结构和数值是否有效。
    fn is_finite(&self) -> bool;
    /// 计算 `J^T r`。
    fn gradient(&self, residual: &[f64]) -> Vec<f64>;
    /// 计算 `J^T J`。
    fn normal_matrix(&self) -> Vec<Vec<f64>>;
    /// 计算带残差行度量的 `J^T W J`。
    fn weighted_normal_matrix(&self, row_metric: &[f64]) -> Vec<Vec<f64>>;
    /// 直接装配稀疏 `J^T W J`；稠密实现返回 `None`。
    fn sparse_weighted_normal_matrix(&self, _row_metric: &[f64]) -> Option<CsrMatrix> {
        None
    }
    /// 直接装配实体分块 `J^T W J`；无块布局的实现返回 `None`。
    fn variable_block_weighted_normal_matrix(
        &self,
        _row_metric: &[f64],
    ) -> Option<VariableBlockCsrMatrix> {
        None
    }
    /// 计算 `J x`。
    fn multiply(&self, vector: &[f64]) -> Vec<f64>;
}

impl JacobianMatrix for Vec<Vec<f64>> {
    fn rows(&self) -> usize {
        self.len()
    }
    fn columns(&self) -> usize {
        self.first().map_or(0, Vec::len)
    }
    fn is_finite(&self) -> bool {
        let columns = self.columns();
        self.iter()
            .all(|row| row.len() == columns && row.iter().all(|value| value.is_finite()))
    }
    fn gradient(&self, residual: &[f64]) -> Vec<f64> {
        gradient(self, residual)
    }
    fn normal_matrix(&self) -> Vec<Vec<f64>> {
        normal_matrix(self)
    }
    fn weighted_normal_matrix(&self, row_metric: &[f64]) -> Vec<Vec<f64>> {
        let columns = self.columns();
        let mut result = alloc::vec![alloc::vec![0.0;columns];columns];
        for (row, weight) in self.iter().zip(row_metric) {
            for first in 0..columns {
                for second in first..columns {
                    result[first][second] += weight * row[first] * row[second];
                }
            }
        }
        mirror_upper_triangle(&mut result);
        result
    }
    fn multiply(&self, vector: &[f64]) -> Vec<f64> {
        self.iter()
            .map(|row| {
                row.iter()
                    .zip(vector)
                    .map(|(left, right)| left * right)
                    .sum()
            })
            .collect()
    }
}

impl JacobianMatrix for DenseMatrix {
    fn rows(&self) -> usize {
        DenseMatrix::rows(self)
    }
    fn columns(&self) -> usize {
        DenseMatrix::columns(self)
    }
    fn is_finite(&self) -> bool {
        self.as_slice().iter().all(|value| value.is_finite())
    }
    fn gradient(&self, residual: &[f64]) -> Vec<f64> {
        DenseVector::new(residual.to_vec())
            .ok()
            .and_then(|value| self.transpose_multiply_vector(&value).ok())
            .map_or_else(
                || alloc::vec![f64::NAN; self.columns()],
                DenseVector::into_values,
            )
    }
    fn normal_matrix(&self) -> Vec<Vec<f64>> {
        self.gram(0.0)
            .map_or_else(|_| Vec::new(), |matrix| matrix.to_rows())
    }
    fn weighted_normal_matrix(&self, row_metric: &[f64]) -> Vec<Vec<f64>> {
        self.to_rows().weighted_normal_matrix(row_metric)
    }
    fn multiply(&self, vector: &[f64]) -> Vec<f64> {
        DenseVector::new(vector.to_vec())
            .ok()
            .and_then(|value| self.multiply_vector(&value).ok())
            .map_or_else(
                || alloc::vec![f64::NAN; self.rows()],
                DenseVector::into_values,
            )
    }
}

impl JacobianMatrix for CsrMatrix {
    fn rows(&self) -> usize {
        CsrMatrix::rows(self)
    }
    fn columns(&self) -> usize {
        CsrMatrix::columns(self)
    }
    fn is_finite(&self) -> bool {
        self.values().iter().all(|value| value.is_finite())
    }
    fn gradient(&self, residual: &[f64]) -> Vec<f64> {
        let mut result = alloc::vec![0.0; self.columns()];
        for (row, residual_value) in residual.iter().copied().enumerate().take(self.rows()) {
            for entry in self.row_offsets()[row]..self.row_offsets()[row + 1] {
                result[self.column_indices()[entry]] += self.values()[entry] * residual_value;
            }
        }
        result
    }
    fn normal_matrix(&self) -> Vec<Vec<f64>> {
        let mut result = alloc::vec![alloc::vec![0.0; self.columns()]; self.columns()];
        for row in 0..self.rows() {
            let range = self.row_offsets()[row]..self.row_offsets()[row + 1];
            for left in range.clone() {
                let first = self.column_indices()[left];
                for right in left..range.end {
                    let second = self.column_indices()[right];
                    result[first][second] += self.values()[left] * self.values()[right];
                }
            }
        }
        mirror_upper_triangle(&mut result);
        result
    }
    fn weighted_normal_matrix(&self, row_metric: &[f64]) -> Vec<Vec<f64>> {
        let mut result = alloc::vec![alloc::vec![0.0;self.columns()];self.columns()];
        for row in 0..self.rows() {
            let weight = row_metric.get(row).copied().unwrap_or(0.0);
            let range = self.row_offsets()[row]..self.row_offsets()[row + 1];
            for left in range.clone() {
                let first = self.column_indices()[left];
                for right in left..range.end {
                    let second = self.column_indices()[right];
                    result[first][second] += weight * self.values()[left] * self.values()[right];
                }
            }
        }
        mirror_upper_triangle(&mut result);
        result
    }
    fn sparse_weighted_normal_matrix(&self, row_metric: &[f64]) -> Option<CsrMatrix> {
        assemble_weighted_sparse_gram(self, row_metric, 0.0).ok()
    }
    fn multiply(&self, vector: &[f64]) -> Vec<f64> {
        DenseVector::new(vector.to_vec())
            .ok()
            .and_then(|value| self.multiply_vector(&value).ok())
            .map_or_else(
                || alloc::vec![f64::NAN; self.rows()],
                DenseVector::into_values,
            )
    }
}

/// 将上三角按原行列次序回填到下三角，不改变任何浮点累计路径。
fn mirror_upper_triangle(matrix: &mut [Vec<f64>]) {
    for row in 1..matrix.len() {
        let (previous_rows, current_and_later) = matrix.split_at_mut(row);
        let current_row = &mut current_and_later[0];
        for (column, source_row) in previous_rows.iter().enumerate() {
            current_row[column] = source_row[row];
        }
    }
}

/// 兼容旧调用方的原生 CSR Jacobian 包装。
#[derive(Debug, Clone, PartialEq)]
pub struct SparseJacobian {
    matrix: CsrMatrix,
    variable_blocks: Option<VariableBlockCsrMatrix>,
    valid: bool,
}

impl SparseJacobian {
    /// 直接接管已经装配完成的原生 CSR，避免跨层稠密化和重复装配。
    pub fn from_csr(matrix: CsrMatrix) -> Self {
        let valid = matrix.is_finite();
        Self {
            matrix,
            variable_blocks: None,
            valid,
        }
    }

    /// 直接接管可变块 CSR，并生成保留块结构零的标量 CSR 视图。
    pub fn from_variable_blocks(
        variable_blocks: VariableBlockCsrMatrix,
    ) -> Result<Self, SparseMatrixError> {
        let matrix = variable_blocks.to_csr_preserving_blocks()?;
        Ok(Self {
            matrix,
            variable_blocks: Some(variable_blocks),
            valid: true,
        })
    }

    /// 从逐行 `(列索引, 数值)` 条目构造 CSR。
    pub fn from_rows(columns: usize, rows: Vec<Vec<(usize, f64)>>) -> Self {
        let mut coo = CooMatrix::new(rows.len(), columns);
        let mut valid = true;
        for (row, entries) in rows.into_iter().enumerate() {
            for (column, value) in entries {
                if !value.is_finite() {
                    valid = false;
                }
                if coo.push(row, column, value).is_err() {
                    valid = false;
                }
            }
        }
        let matrix = coo.to_csr(0.0).unwrap_or_else(|_| {
            CooMatrix::new(0, columns)
                .to_csr(0.0)
                .expect("空 COO 必须可转换")
        });
        Self {
            matrix,
            variable_blocks: None,
            valid,
        }
    }

    /// 将稠密矩阵压缩为 CSR，小于阈值的元素视为结构零。
    pub fn from_dense(matrix: &[Vec<f64>], zero_tolerance: f64) -> Self {
        let columns = matrix.first().map_or(0, Vec::len);
        let structurally_valid = matrix
            .iter()
            .all(|row| row.len() == columns && row.iter().all(|value| value.is_finite()));
        let rows = matrix
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .filter_map(|(column, value)| {
                        (value.abs() > zero_tolerance).then_some((column, *value))
                    })
                    .collect()
            })
            .collect();
        let mut result = Self::from_rows(columns, rows);
        result.valid &= structurally_valid;
        result
    }

    /// 返回原生 CSR 矩阵。
    pub fn as_csr(&self) -> &CsrMatrix {
        &self.matrix
    }

    /// 按残差方程组和参数实体分区附着可变尺寸块布局。
    pub fn with_variable_block_layout(
        mut self,
        row_partitions: &[usize],
        column_partitions: &[usize],
    ) -> Self {
        match VariableBlockCsrMatrix::from_csr(
            &self.matrix,
            row_partitions.to_vec(),
            column_partitions.to_vec(),
        ) {
            Ok(blocks) => self.variable_blocks = Some(blocks),
            Err(_) => self.valid = false,
        }
        self
    }

    /// 返回附着的异构实体块布局。
    pub fn variable_blocks(&self) -> Option<&VariableBlockCsrMatrix> {
        self.variable_blocks.as_ref()
    }

    /// 返回非零元数量。
    pub fn non_zero_count(&self) -> usize {
        self.matrix.nonzero_count()
    }
}

impl JacobianMatrix for SparseJacobian {
    fn rows(&self) -> usize {
        self.matrix.rows()
    }
    fn columns(&self) -> usize {
        self.matrix.columns()
    }
    fn is_finite(&self) -> bool {
        self.valid && self.matrix.is_finite()
    }
    fn gradient(&self, residual: &[f64]) -> Vec<f64> {
        self.variable_blocks
            .as_ref()
            .and_then(|blocks| {
                DenseVector::new(residual.to_vec())
                    .ok()
                    .and_then(|value| blocks.transpose_multiply_vector(&value).ok())
                    .map(DenseVector::into_values)
            })
            .unwrap_or_else(|| self.matrix.gradient(residual))
    }
    fn normal_matrix(&self) -> Vec<Vec<f64>> {
        self.matrix.normal_matrix()
    }
    fn weighted_normal_matrix(&self, row_metric: &[f64]) -> Vec<Vec<f64>> {
        self.matrix.weighted_normal_matrix(row_metric)
    }
    fn sparse_weighted_normal_matrix(&self, row_metric: &[f64]) -> Option<CsrMatrix> {
        if let Some(normal) = self.variable_block_weighted_normal_matrix(row_metric) {
            return Some(normal).and_then(|normal| normal.to_csr_preserving_blocks().ok());
        }
        self.matrix.sparse_weighted_normal_matrix(row_metric)
    }
    fn variable_block_weighted_normal_matrix(
        &self,
        row_metric: &[f64],
    ) -> Option<VariableBlockCsrMatrix> {
        self.variable_blocks
            .as_ref()
            .and_then(|blocks| assemble_weighted_variable_block_gram(blocks, row_metric, 0.0).ok())
    }
    fn multiply(&self, vector: &[f64]) -> Vec<f64> {
        self.variable_blocks
            .as_ref()
            .and_then(|blocks| {
                DenseVector::new(vector.to_vec())
                    .ok()
                    .and_then(|value| blocks.multiply_vector(&value).ok())
                    .map(DenseVector::into_values)
            })
            .unwrap_or_else(|| self.matrix.multiply(vector))
    }
}
