//! 固定对称特征分解布局适配；有符号谱由同一公共对称核计算。
use crate::{SpectralDiagnostics, SpectralError, spectral::decompose_symmetric};
use core::ops::Neg;
use rcmg_core::{FloatScalar, Mat4, XYZW};

/// 4×4实对称特征分解；构造顺序未排序，可调用sort_descending。
#[derive(Debug, Clone, Copy)]
pub struct Eigen4<T: FloatScalar> {
    /// 有符号特征值，与特征向量列一一对应。
    pub eigenvalues: XYZW<T>,
    /// 完整正交特征向量矩阵。
    pub eigenvectors: Mat4<T>,
}
impl<T: FloatScalar + Neg<Output = T>> Eigen4<T> {
    /// 保留原构造签名，合法零/秩亏矩阵仍返回有限正交基。
    /// # Panics
    /// 非法、非对称、无法表达或未收敛输入会明确失败；使用try_new_symmetric可恢复。
    pub fn new_symmetric(matrix: Mat4<T>, max_iterations: usize, tolerance: T) -> Self {
        Self::try_new_symmetric(matrix, max_iterations, tolerance)
            .expect("对称特征分解失败；请使用try_new_symmetric处理错误")
            .0
    }
    /// 相对容差与实际机器精度分别报告，预算不足不发布未认证结果。
    pub fn try_new_symmetric(
        matrix: Mat4<T>,
        max_iterations: usize,
        tolerance: T,
    ) -> Result<(Self, SpectralDiagnostics<T>), SpectralError> {
        let mut data = to_rows(matrix);
        let mut vectors = [T::zero(); 16];
        let report = decompose_symmetric(&mut data, &mut vectors, 4, max_iterations, tolerance)?;
        if !report.converged {
            return Err(SpectralError::NoConvergence);
        }
        Ok((
            Self {
                eigenvalues: XYZW::new(data[0], data[5], data[10], data[15]),
                eigenvectors: from_rows(vectors),
            },
            report,
        ))
    }
    /// 按降序排序特征值和特征向量
    pub fn sort_descending(mut self) -> Self {
        let mut vals = [
            (self.eigenvalues.x, self.eigenvectors.x_axis),
            (self.eigenvalues.y, self.eigenvectors.y_axis),
            (self.eigenvalues.z, self.eigenvectors.z_axis),
            (self.eigenvalues.w, self.eigenvectors.w_axis),
        ];

        for i in 0..4 {
            for j in 0..3 - i {
                if vals[j].0 < vals[j + 1].0 {
                    vals.swap(j, j + 1);
                }
            }
        }

        self.eigenvalues = XYZW::new(vals[0].0, vals[1].0, vals[2].0, vals[3].0);
        self.eigenvectors = Mat4::from_cols(vals[0].1, vals[1].1, vals[2].1, vals[3].1);

        self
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
