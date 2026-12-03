//! 2×2布局适配，不另写求根或特征向量算法。
use crate::{SpectralDiagnostics, SpectralError, spectral::decompose_symmetric};
use core::ops::Neg;
use rcmg_core::{FloatScalar, Mat2, XY};

/// 2×2实对称有符号特征分解，特征向量按列与特征值配对。
#[derive(Debug, Clone, Copy)]
pub struct Eigen2<T: FloatScalar> {
    /// 两个有符号特征值，初始顺序未排序。
    pub eigenvalues: XY<T>,
    /// 完整正交特征向量矩阵。
    pub eigenvectors: Mat2<T>,
}

impl<T: FloatScalar + Neg<Output = T>> Eigen2<T> {
    /// 复用公共对称谱核，预算不足、非法数值或非对称输入显式失败。
    pub fn try_new_symmetric(
        matrix: Mat2<T>,
        max_iterations: usize,
        tolerance: T,
    ) -> Result<(Self, SpectralDiagnostics<T>), SpectralError> {
        let mut data = [
            matrix.x_axis.x,
            matrix.y_axis.x,
            matrix.x_axis.y,
            matrix.y_axis.y,
        ];
        let mut vectors = [T::zero(); 4];
        let report = decompose_symmetric(&mut data, &mut vectors, 2, max_iterations, tolerance)?;
        if !report.converged {
            return Err(SpectralError::NoConvergence);
        }
        Ok((
            Self {
                eigenvalues: XY::new(data[0], data[3]),
                eigenvectors: Mat2::from_cols(
                    XY::new(vectors[0], vectors[2]),
                    XY::new(vectors[1], vectors[3]),
                ),
            },
            report,
        ))
    }

    /// 按有符号特征值降序排列，始终同步交换对应的特征向量。
    pub fn sort_descending(mut self) -> Self {
        if self.eigenvalues.x < self.eigenvalues.y {
            core::mem::swap(&mut self.eigenvalues.x, &mut self.eigenvalues.y);
            core::mem::swap(&mut self.eigenvectors.x_axis, &mut self.eigenvectors.y_axis);
        }
        self
    }
}
