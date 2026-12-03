//! SIMD 优化的 4x4 矩阵（仅 f32）
//!
//! 使用原生 SIMD 寄存器存储，避免数据重组开销

#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

use crate::Mat4;
#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
use crate::XYZW;

/// SIMD 优化的 4x4 矩阵（f32，列主序）
///
/// 直接使用 4 个 __m128 寄存器存储，避免 AoS 布局的数据重组开销
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct Mat4Simd {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    pub(crate) cols: [__m128; 4],
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    pub(crate) cols: [[f32; 4]; 4],
}

impl Mat4Simd {
    /// 单位矩阵
    #[inline]
    pub fn identity() -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                cols: [
                    _mm_set_ps(0.0, 0.0, 0.0, 1.0),
                    _mm_set_ps(0.0, 0.0, 1.0, 0.0),
                    _mm_set_ps(0.0, 1.0, 0.0, 0.0),
                    _mm_set_ps(1.0, 0.0, 0.0, 0.0),
                ],
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                cols: [
                    [1.0, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }
        }
    }

    /// 从标准 Mat4 转换（零拷贝优化）
    #[inline]
    pub fn from_mat4(m: Mat4<f32>) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            // 使用 loadu 直接加载，避免 set_ps 的多次标量操作
            Self {
                cols: [
                    _mm_loadu_ps(&m.x_axis.x as *const f32),
                    _mm_loadu_ps(&m.y_axis.x as *const f32),
                    _mm_loadu_ps(&m.z_axis.x as *const f32),
                    _mm_loadu_ps(&m.w_axis.x as *const f32),
                ],
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                cols: [
                    [m.x_axis.x, m.x_axis.y, m.x_axis.z, m.x_axis.w],
                    [m.y_axis.x, m.y_axis.y, m.y_axis.z, m.y_axis.w],
                    [m.z_axis.x, m.z_axis.y, m.z_axis.z, m.z_axis.w],
                    [m.w_axis.x, m.w_axis.y, m.w_axis.z, m.w_axis.w],
                ],
            }
        }
    }

    /// 转换为标准 Mat4（零拷贝优化）
    #[inline]
    pub fn to_mat4(self) -> Mat4<f32> {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            // 直接使用 transmute，避免中间数组和多次 XYZW::new 调用
            // 安全性：Mat4 和 Mat4Simd 内存布局完全一致（都是 4 个 f32x4）
            core::mem::transmute(self)
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Mat4 {
                x_axis: XYZW::new(
                    self.cols[0][0],
                    self.cols[0][1],
                    self.cols[0][2],
                    self.cols[0][3],
                ),
                y_axis: XYZW::new(
                    self.cols[1][0],
                    self.cols[1][1],
                    self.cols[1][2],
                    self.cols[1][3],
                ),
                z_axis: XYZW::new(
                    self.cols[2][0],
                    self.cols[2][1],
                    self.cols[2][2],
                    self.cols[2][3],
                ),
                w_axis: XYZW::new(
                    self.cols[3][0],
                    self.cols[3][1],
                    self.cols[3][2],
                    self.cols[3][3],
                ),
            }
        }
    }

    /// 矩阵乘法（高度优化）
    #[inline]
    fn mul_impl(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            // 手动展开循环，避免循环开销
            // 计算第 0 列
            let b0_xxxx = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b00_00_00_00);
            let b0_yyyy = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b01_01_01_01);
            let b0_zzzz = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b10_10_10_10);
            let b0_wwww = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b11_11_11_11);

            let r0 = _mm_mul_ps(self.cols[0], b0_xxxx);
            let r0 = _mm_add_ps(r0, _mm_mul_ps(self.cols[1], b0_yyyy));
            let r0 = _mm_add_ps(r0, _mm_mul_ps(self.cols[2], b0_zzzz));
            let r0 = _mm_add_ps(r0, _mm_mul_ps(self.cols[3], b0_wwww));

            // 计算第 1 列
            let b1_xxxx = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b00_00_00_00);
            let b1_yyyy = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b01_01_01_01);
            let b1_zzzz = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b10_10_10_10);
            let b1_wwww = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b11_11_11_11);

            let r1 = _mm_mul_ps(self.cols[0], b1_xxxx);
            let r1 = _mm_add_ps(r1, _mm_mul_ps(self.cols[1], b1_yyyy));
            let r1 = _mm_add_ps(r1, _mm_mul_ps(self.cols[2], b1_zzzz));
            let r1 = _mm_add_ps(r1, _mm_mul_ps(self.cols[3], b1_wwww));

            // 计算第 2 列
            let b2_xxxx = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b00_00_00_00);
            let b2_yyyy = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b01_01_01_01);
            let b2_zzzz = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b10_10_10_10);
            let b2_wwww = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b11_11_11_11);

            let r2 = _mm_mul_ps(self.cols[0], b2_xxxx);
            let r2 = _mm_add_ps(r2, _mm_mul_ps(self.cols[1], b2_yyyy));
            let r2 = _mm_add_ps(r2, _mm_mul_ps(self.cols[2], b2_zzzz));
            let r2 = _mm_add_ps(r2, _mm_mul_ps(self.cols[3], b2_wwww));

            // 计算第 3 列
            let b3_xxxx = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b00_00_00_00);
            let b3_yyyy = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b01_01_01_01);
            let b3_zzzz = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b10_10_10_10);
            let b3_wwww = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b11_11_11_11);

            let r3 = _mm_mul_ps(self.cols[0], b3_xxxx);
            let r3 = _mm_add_ps(r3, _mm_mul_ps(self.cols[1], b3_yyyy));
            let r3 = _mm_add_ps(r3, _mm_mul_ps(self.cols[2], b3_zzzz));
            let r3 = _mm_add_ps(r3, _mm_mul_ps(self.cols[3], b3_wwww));

            Self {
                cols: [r0, r1, r2, r3],
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            // 标量回退实现
            let mut result = [[0.0f32; 4]; 4];
            for (i, column) in result.iter_mut().enumerate() {
                for (j, value) in column.iter_mut().enumerate() {
                    *value = self.cols[0][j] * rhs.cols[i][0]
                        + self.cols[1][j] * rhs.cols[i][1]
                        + self.cols[2][j] * rhs.cols[i][2]
                        + self.cols[3][j] * rhs.cols[i][3];
                }
            }
            Self { cols: result }
        }
    }

    /// 矩阵乘法（使用 FMA 指令，需要 FMA 支持）
    #[inline]
    #[cfg(target_feature = "fma")]
    pub fn mul_fma(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            // 计算第 0 列
            let b0_xxxx = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b00_00_00_00);
            let b0_yyyy = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b01_01_01_01);
            let b0_zzzz = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b10_10_10_10);
            let b0_wwww = _mm_shuffle_ps(rhs.cols[0], rhs.cols[0], 0b11_11_11_11);

            let r0 = _mm_mul_ps(self.cols[0], b0_xxxx);
            let r0 = _mm_fmadd_ps(self.cols[1], b0_yyyy, r0);
            let r0 = _mm_fmadd_ps(self.cols[2], b0_zzzz, r0);
            let r0 = _mm_fmadd_ps(self.cols[3], b0_wwww, r0);

            // 计算第 1 列
            let b1_xxxx = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b00_00_00_00);
            let b1_yyyy = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b01_01_01_01);
            let b1_zzzz = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b10_10_10_10);
            let b1_wwww = _mm_shuffle_ps(rhs.cols[1], rhs.cols[1], 0b11_11_11_11);

            let r1 = _mm_mul_ps(self.cols[0], b1_xxxx);
            let r1 = _mm_fmadd_ps(self.cols[1], b1_yyyy, r1);
            let r1 = _mm_fmadd_ps(self.cols[2], b1_zzzz, r1);
            let r1 = _mm_fmadd_ps(self.cols[3], b1_wwww, r1);

            // 计算第 2 列
            let b2_xxxx = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b00_00_00_00);
            let b2_yyyy = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b01_01_01_01);
            let b2_zzzz = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b10_10_10_10);
            let b2_wwww = _mm_shuffle_ps(rhs.cols[2], rhs.cols[2], 0b11_11_11_11);

            let r2 = _mm_mul_ps(self.cols[0], b2_xxxx);
            let r2 = _mm_fmadd_ps(self.cols[1], b2_yyyy, r2);
            let r2 = _mm_fmadd_ps(self.cols[2], b2_zzzz, r2);
            let r2 = _mm_fmadd_ps(self.cols[3], b2_wwww, r2);

            // 计算第 3 列
            let b3_xxxx = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b00_00_00_00);
            let b3_yyyy = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b01_01_01_01);
            let b3_zzzz = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b10_10_10_10);
            let b3_wwww = _mm_shuffle_ps(rhs.cols[3], rhs.cols[3], 0b11_11_11_11);

            let r3 = _mm_mul_ps(self.cols[0], b3_xxxx);
            let r3 = _mm_fmadd_ps(self.cols[1], b3_yyyy, r3);
            let r3 = _mm_fmadd_ps(self.cols[2], b3_zzzz, r3);
            let r3 = _mm_fmadd_ps(self.cols[3], b3_wwww, r3);

            Self {
                cols: [r0, r1, r2, r3],
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.mul(rhs)
        }
    }

    /// 转置
    #[inline]
    pub fn transpose(self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            let tmp0 = _mm_unpacklo_ps(self.cols[0], self.cols[1]);
            let tmp2 = _mm_unpackhi_ps(self.cols[0], self.cols[1]);
            let tmp1 = _mm_unpacklo_ps(self.cols[2], self.cols[3]);
            let tmp3 = _mm_unpackhi_ps(self.cols[2], self.cols[3]);

            Self {
                cols: [
                    _mm_movelh_ps(tmp0, tmp1),
                    _mm_movehl_ps(tmp1, tmp0),
                    _mm_movelh_ps(tmp2, tmp3),
                    _mm_movehl_ps(tmp3, tmp2),
                ],
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            let mut result = [[0.0f32; 4]; 4];
            for (i, column) in result.iter_mut().enumerate() {
                for (j, value) in column.iter_mut().enumerate() {
                    *value = self.cols[j][i];
                }
            }
            Self { cols: result }
        }
    }

    /// 行列式
    ///
    /// 计算 4x4 矩阵的行列式。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::{Mat4Simd, Mat4, XYZW};
    ///
    /// let m = Mat4::from_cols(
    ///     XYZW::new(1.0, 0.0, 0.0, 0.0),
    ///     XYZW::new(0.0, 2.0, 0.0, 0.0),
    ///     XYZW::new(0.0, 0.0, 3.0, 0.0),
    ///     XYZW::new(0.0, 0.0, 0.0, 4.0),
    /// );
    ///
    /// let simd = Mat4Simd::from_mat4(m);
    /// assert!((simd.determinant() - 24.0).abs() < 1e-6);
    /// ```
    #[inline]
    pub fn determinant(self) -> f32 {
        self.to_mat4().determinant()
    }

    /// 逆矩阵
    ///
    /// 计算 4x4 矩阵的逆矩阵。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::{Mat4Simd, Mat4, XYZW};
    ///
    /// let m = Mat4::from_cols(
    ///     XYZW::new(2.0, 0.0, 0.0, 0.0),
    ///     XYZW::new(0.0, 3.0, 0.0, 0.0),
    ///     XYZW::new(0.0, 0.0, 4.0, 0.0),
    ///     XYZW::new(0.0, 0.0, 0.0, 5.0),
    /// );
    ///
    /// let simd = Mat4Simd::from_mat4(m);
    /// let inv = simd.inverse();
    /// let identity = simd * inv;
    ///
    /// // 验证 A * A⁻¹ = I
    /// let result = identity.to_mat4();
    /// assert!((result.x_axis.x - 1.0).abs() < 1e-6);
    /// assert!((result.y_axis.y - 1.0).abs() < 1e-6);
    /// ```
    #[inline]
    pub fn inverse(self) -> Self {
        Self::from_mat4(self.to_mat4().inverse())
    }
}

impl core::fmt::Debug for Mat4Simd {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.to_mat4().fmt(f)
    }
}

// 实现标准 Mul trait
impl core::ops::Mul for Mat4Simd {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_impl(rhs)
    }
}

#[cfg(test)]
mod tests;
