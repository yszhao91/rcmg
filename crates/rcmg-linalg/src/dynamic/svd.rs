//! 动态维稠密矩阵的 one-sided Jacobi SVD。

use alloc::vec::Vec;

use super::{DenseMatrix, DenseVector, LinearAlgebraError};
use crate::{
    SpectralDiagnostics, SpectralError,
    spectral::{SvdBuffers, decompose_svd},
};

/// 动态 SVD 配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DenseSvdOptions {
    /// 相对奇异值与列正交收敛容差，须有限且严格位于(0,1)。
    pub relative_tolerance: f64,
    /// 最大 Jacobi 扫描次数。
    pub maximum_sweeps: usize,
}

impl Default for DenseSvdOptions {
    fn default() -> Self {
        Self {
            relative_tolerance: 1.0e-12,
            maximum_sweeps: 64,
        }
    }
}

/// 动态矩阵的 SVD 分解与数值诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct DenseSvd {
    left_vectors: DenseMatrix,
    singular_values: Vec<f64>,
    right_vectors: DenseMatrix,
    rank: usize,
    diagnostics: SpectralDiagnostics<f64>,
    row_count: usize,
    column_count: usize,
}

impl DenseSvd {
    /// 固定/动态接口共用借入缓冲one-sided核；保留未收敛候选及其明确诊断。
    /// 工作内存为O(mn+n²)，每次扫描为O(mn²)，最多运行maximum_sweeps次。
    /// 统一缩放避免Gram平方溢出；无法表达的输入相对范围及输出显式拒绝。
    pub fn decompose(
        matrix: &DenseMatrix,
        options: DenseSvdOptions,
    ) -> Result<Self, LinearAlgebraError> {
        let rows = matrix.rows();
        let columns = matrix.columns();
        let right_count = columns
            .checked_mul(columns)
            .ok_or(LinearAlgebraError::DimensionMismatch)?;
        let thin = rows.min(columns);
        let left_count = rows
            .checked_mul(thin)
            .ok_or(LinearAlgebraError::DimensionMismatch)?;
        let mut transformed = matrix.as_slice().to_vec();
        let mut right = alloc::vec![0.0; right_count];
        let mut left = alloc::vec![0.0; left_count];
        let mut singular_values = alloc::vec![0.0; columns];
        let mut scratch = alloc::vec![0.0; rows];
        let diagnostics = decompose_svd(
            SvdBuffers {
                matrix: &mut transformed,
                right: &mut right,
                singular: &mut singular_values,
                left: &mut left,
                scratch: &mut scratch,
            },
            (rows, columns),
            options.maximum_sweeps,
            options.relative_tolerance,
        )
        .map_err(map_error)?;
        let maximum = singular_values.first().copied().unwrap_or(0.0);
        // 数值秩沿原相对截断合同；奇异谱不因为秩阈值被覆盖为零。
        let rank_threshold = options.relative_tolerance * maximum * rows.max(columns) as f64;
        let rank = singular_values
            .iter()
            .filter(|&&v| v > rank_threshold)
            .count()
            .min(thin);
        Ok(Self {
            left_vectors: DenseMatrix::new(rows, thin, left)?,
            singular_values,
            right_vectors: DenseMatrix::new(columns, columns, right)?,
            rank,
            diagnostics,
            row_count: rows,
            column_count: columns,
        })
    }

    /// 共享核的实际有效精度、残差及工作量。
    pub fn diagnostics(&self) -> SpectralDiagnostics<f64> {
        self.diagnostics
    }
    /// 返回薄左奇异向量矩阵；收敛时包括补齐的零奇异方向正交列。
    pub fn left_vectors(&self) -> &DenseMatrix {
        &self.left_vectors
    }
    /// 返回按降序排列的奇异值，数量等于原矩阵列数。
    pub fn singular_values(&self) -> &[f64] {
        &self.singular_values
    }
    /// 返回完整右奇异向量矩阵 `V`。
    pub fn right_vectors(&self) -> &DenseMatrix {
        &self.right_vectors
    }
    /// 返回数值秩。
    pub fn rank(&self) -> usize {
        self.rank
    }
    /// 返回右零空间维数。
    pub fn nullity(&self) -> usize {
        self.column_count.saturating_sub(self.rank)
    }
    /// 返回实际 Jacobi 扫描次数。
    pub fn sweeps(&self) -> usize {
        self.diagnostics.sweeps
    }
    /// 返回列正交扫描是否在预算内收敛。
    pub fn converged(&self) -> bool {
        self.diagnostics.converged
    }

    /// 返回最大与最小非零奇异值之比。
    pub fn condition_number(&self) -> f64 {
        if self.rank == 0 {
            f64::INFINITY
        } else {
            self.singular_values[0] / self.singular_values[self.rank - 1]
        }
    }

    /// 返回由右奇异向量组成的零空间基矩阵。
    pub fn right_null_space(&self) -> DenseMatrix {
        let mut basis = DenseMatrix::zeros(self.column_count, self.nullity());
        for column in 0..self.nullity() {
            for row in 0..self.column_count {
                basis[(row, column)] = self.right_vectors[(row, self.rank + column)];
            }
        }
        basis
    }

    /// 使用截断伪逆求解最小范数最小二乘问题。
    pub fn solve_pseudoinverse(
        &self,
        right_hand_side: &DenseVector,
    ) -> Result<DenseVector, LinearAlgebraError> {
        if !self.converged() {
            return Err(LinearAlgebraError::NoConvergence);
        }
        if right_hand_side.len() != self.row_count {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut solution = alloc::vec![0.0; self.column_count];
        for singular in 0..self.rank {
            let projection = (0..self.row_count)
                .map(|row| self.left_vectors[(row, singular)] * right_hand_side[row])
                .sum::<f64>()
                / self.singular_values[singular];
            for (row, value) in solution.iter_mut().enumerate() {
                *value += self.right_vectors[(row, singular)] * projection;
            }
        }
        DenseVector::new(solution)
    }
}

fn map_error(error: SpectralError) -> LinearAlgebraError {
    match error {
        SpectralError::DimensionMismatch => LinearAlgebraError::DimensionMismatch,
        SpectralError::InvalidOptions => LinearAlgebraError::InvalidOptions,
        SpectralError::NonFiniteInput => LinearAlgebraError::NonFiniteInput,
        SpectralError::NotSymmetric => LinearAlgebraError::NotSymmetric,
        SpectralError::NumericalRange => LinearAlgebraError::NumericalRange,
        SpectralError::NoConvergence => LinearAlgebraError::NoConvergence,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_rank_nullity_and_pseudoinverse_solution() {
        let matrix = DenseMatrix::from_rows(&[vec![1.0, 2.0, 3.0], vec![2.0, 4.0, 6.0]]).unwrap();
        let decomposition = DenseSvd::decompose(&matrix, DenseSvdOptions::default()).unwrap();
        assert_eq!(decomposition.rank(), 1);
        assert_eq!(decomposition.nullity(), 2);
        let rhs = DenseVector::new(vec![1.0, 2.0]).unwrap();
        let solution = decomposition.solve_pseudoinverse(&rhs).unwrap();
        let reconstructed = matrix.multiply_vector(&solution).unwrap();
        assert!((reconstructed[0] - 1.0).abs() < 1.0e-9);
        assert!((reconstructed[1] - 2.0).abs() < 1.0e-9);
    }
}
