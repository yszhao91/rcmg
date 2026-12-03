//! 固定维矩阵只做布局适配，SVD数值迭代归spectral公共核。
use crate::{
    SpectralDiagnostics, SpectralError,
    spectral::{SvdBuffers, decompose_svd},
};
use core::ops::Neg;
use rcmg_core::{FloatScalar, Mat4, Scalar, XYZW};

/// 4×4奇异值分解；U/V是完整正交基，奇异值按降序排列。
#[derive(Debug, Clone)]
pub struct SVD4<T: Scalar> {
    /// 完整左奇异向量矩阵。
    pub u: Mat4<T>,
    /// 降序非负奇异值。
    pub singular_values: XYZW<T>,
    /// 完整右奇异向量矩阵。
    pub v: Mat4<T>,
}
impl<T: FloatScalar + Neg<Output = T>> SVD4<T> {
    /// 保留旧Option入口；非法输入或预算未收敛返回None。
    /// tolerance现在是无量纲列相关阈值；rank/pseudo_inverse阈值仍是绝对谱值。
    /// 工作精度下限可通过decompose_checked返回的诊断查看。
    pub fn decompose(matrix: Mat4<T>, max_iterations: usize, tolerance: T) -> Option<Self> {
        Self::decompose_checked(matrix, max_iterations, tolerance)
            .ok()
            .map(|(value, _)| value)
    }
    /// 返回分解及实际精度/扫描诊断；不降低泛型到f32或隐藏未收敛。
    pub fn decompose_checked(
        matrix: Mat4<T>,
        max_iterations: usize,
        tolerance: T,
    ) -> Result<(Self, SpectralDiagnostics<T>), SpectralError> {
        let mut data = to_rows(matrix);
        let mut right = [T::zero(); 16];
        let mut left = [T::zero(); 16];
        let mut singular = [T::zero(); 4];
        let mut scratch = [T::zero(); 4];
        let report = decompose_svd(
            SvdBuffers {
                matrix: &mut data,
                right: &mut right,
                singular: &mut singular,
                left: &mut left,
                scratch: &mut scratch,
            },
            (4, 4),
            max_iterations,
            tolerance,
        )?;
        if !report.converged {
            return Err(SpectralError::NoConvergence);
        }
        Ok((
            Self {
                u: from_rows(left),
                singular_values: XYZW::new(singular[0], singular[1], singular[2], singular[3]),
                v: from_rows(right),
            },
            report,
        ))
    }
    /// 计算矩阵的伪逆
    ///
    /// 使用 SVD 分解计算 Moore-Penrose 伪逆：A^+ = V * Σ^+ * U^T
    pub fn pseudo_inverse(&self, tolerance: T) -> Mat4<T> {
        let sigma_inv = XYZW::new(
            if self.singular_values.x > tolerance {
                T::ONE / self.singular_values.x
            } else {
                T::ZERO
            },
            if self.singular_values.y > tolerance {
                T::ONE / self.singular_values.y
            } else {
                T::ZERO
            },
            if self.singular_values.z > tolerance {
                T::ONE / self.singular_values.z
            } else {
                T::ZERO
            },
            if self.singular_values.w > tolerance {
                T::ONE / self.singular_values.w
            } else {
                T::ZERO
            },
        );

        let v_sigma = Mat4::from_cols(
            self.v.x_axis * sigma_inv.x,
            self.v.y_axis * sigma_inv.y,
            self.v.z_axis * sigma_inv.z,
            self.v.w_axis * sigma_inv.w,
        );

        v_sigma * self.u.transpose()
    }

    /// 计算矩阵的秩
    pub fn rank(&self, tolerance: T) -> usize {
        let mut rank = 0;
        if self.singular_values.x > tolerance {
            rank += 1;
        }
        if self.singular_values.y > tolerance {
            rank += 1;
        }
        if self.singular_values.z > tolerance {
            rank += 1;
        }
        if self.singular_values.w > tolerance {
            rank += 1;
        }
        rank
    }

    /// 计算矩阵的条件数（最大奇异值 / 最小奇异值）
    pub fn condition_number(&self) -> T {
        let max_sv = self.singular_values.x;
        let min_sv = self.singular_values.w;

        if min_sv > T::ZERO {
            max_sv / min_sv
        } else {
            T::ONE / T::ZERO
        }
    }
}

fn to_rows<T: FloatScalar>(m: Mat4<T>) -> [T; 16] {
    [
        m.x_axis.x, m.y_axis.x, m.z_axis.x, m.w_axis.x, m.x_axis.y, m.y_axis.y, m.z_axis.y,
        m.w_axis.y, m.x_axis.z, m.y_axis.z, m.z_axis.z, m.w_axis.z, m.x_axis.w, m.y_axis.w,
        m.z_axis.w, m.w_axis.w,
    ]
}
fn from_rows<T: FloatScalar>(data: [T; 16]) -> Mat4<T> {
    Mat4::from_cols(
        XYZW::new(data[0], data[4], data[8], data[12]),
        XYZW::new(data[1], data[5], data[9], data[13]),
        XYZW::new(data[2], data[6], data[10], data[14]),
        XYZW::new(data[3], data[7], data[11], data[15]),
    )
}
