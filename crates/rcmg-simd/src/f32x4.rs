//! 四路单精度向量；原生 intrinsic 与标量回退保持原选择。
#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

mod ops;
mod shuffle;

/// 4 个 f32 的 SIMD 向量（128-bit）
///
/// # 用途
/// - 3D/4D 向量运算
/// - 矩阵运算
/// - 颜色运算
#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct F32x4 {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    inner: __m128,
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    inner: [f32; 4],
}

impl F32x4 {
    /// 创建新的 SIMD 向量
    #[inline]
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_set_ps(w, z, y, x),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [x, y, z, w],
            }
        }
    }

    /// 创建所有元素相同的向量
    #[inline]
    pub fn splat(value: f32) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_set1_ps(value),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self { inner: [value; 4] }
        }
    }

    /// 点积（返回标量）
    #[inline]
    pub fn dot(self, rhs: Self) -> f32 {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            // 使用 SSE4.1 的 _mm_dp_ps 指令（如果可用）
            #[cfg(target_feature = "sse4.1")]
            {
                // 0xFF: 计算所有 4 个分量的点积，结果存储在所有位置
                let result = _mm_dp_ps(self.inner, rhs.inner, 0xFF);
                _mm_cvtss_f32(result)
            }
            #[cfg(not(target_feature = "sse4.1"))]
            {
                // 回退到 SSE3 的 hadd 指令
                let mul = _mm_mul_ps(self.inner, rhs.inner);
                let sum1 = _mm_hadd_ps(mul, mul);
                let sum2 = _mm_hadd_ps(sum1, sum1);
                _mm_cvtss_f32(sum2)
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner[0] * rhs.inner[0]
                + self.inner[1] * rhs.inner[1]
                + self.inner[2] * rhs.inner[2]
                + self.inner[3] * rhs.inner[3]
        }
    }

    /// 4D 点积（使用 SSE4.1 _mm_dp_ps，返回向量）
    #[inline]
    pub fn dot_vec(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            #[cfg(target_feature = "sse4.1")]
            {
                // 0xFF: 计算所有 4 个分量，结果广播到所有位置
                Self {
                    inner: _mm_dp_ps(self.inner, rhs.inner, 0xFF),
                }
            }
            #[cfg(not(target_feature = "sse4.1"))]
            {
                let mul = _mm_mul_ps(self.inner, rhs.inner);
                let sum1 = _mm_hadd_ps(mul, mul);
                let sum2 = _mm_hadd_ps(sum1, sum1);
                Self {
                    inner: _mm_shuffle_ps(sum2, sum2, 0),
                }
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            let dot = self.inner[0] * rhs.inner[0]
                + self.inner[1] * rhs.inner[1]
                + self.inner[2] * rhs.inner[2]
                + self.inner[3] * rhs.inner[3];
            Self {
                inner: [dot, dot, dot, dot],
            }
        }
    }

    /// 平方根
    #[inline]
    pub fn sqrt(self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_sqrt_ps(self.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    crate::scalar_math::sqrtf(self.inner[0]),
                    crate::scalar_math::sqrtf(self.inner[1]),
                    crate::scalar_math::sqrtf(self.inner[2]),
                    crate::scalar_math::sqrtf(self.inner[3]),
                ],
            }
        }
    }

    /// 平方根倒数（快速近似）
    #[inline]
    pub fn rsqrt(self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_rsqrt_ps(self.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    1.0 / crate::scalar_math::sqrtf(self.inner[0]),
                    1.0 / crate::scalar_math::sqrtf(self.inner[1]),
                    1.0 / crate::scalar_math::sqrtf(self.inner[2]),
                    1.0 / crate::scalar_math::sqrtf(self.inner[3]),
                ],
            }
        }
    }

    /// 提取第 i 个元素
    #[inline]
    pub fn extract(self, index: usize) -> f32 {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            match index {
                0 => _mm_cvtss_f32(self.inner),
                1 => _mm_cvtss_f32(_mm_shuffle_ps(self.inner, self.inner, 0b01_01_01_01)),
                2 => _mm_cvtss_f32(_mm_shuffle_ps(self.inner, self.inner, 0b10_10_10_10)),
                3 => _mm_cvtss_f32(_mm_shuffle_ps(self.inner, self.inner, 0b11_11_11_11)),
                _ => {
                    // Safety: Return last component as fallback for out-of-bounds access
                    _mm_cvtss_f32(_mm_shuffle_ps(self.inner, self.inner, 0b11_11_11_11))
                }
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner[index]
        }
    }

    /// 转换为数组
    #[inline]
    pub fn to_array(self) -> [f32; 4] {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            let mut result = [0.0; 4];
            _mm_storeu_ps(result.as_mut_ptr(), self.inner);
            result
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner
        }
    }

    /// 融合乘加：self * a + b
    #[inline]
    pub fn mul_add(self, a: Self, b: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_add_ps(_mm_mul_ps(self.inner, a.inner), b.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    self.inner[0] * a.inner[0] + b.inner[0],
                    self.inner[1] * a.inner[1] + b.inner[1],
                    self.inner[2] * a.inner[2] + b.inner[2],
                    self.inner[3] * a.inner[3] + b.inner[3],
                ],
            }
        }
    }

    /// 融合乘加：self * a + b（mul_add 的别名）
    #[inline]
    pub fn fmadd(self, a: Self, b: Self) -> Self {
        self.mul_add(a, b)
    }

    /// 从原始 __m128 创建（仅 x86/x86_64）
    ///
    /// # Safety
    ///
    /// 调用者必须确保 `inner` 是有效的 __m128 值。
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[inline]
    pub unsafe fn from_raw(inner: __m128) -> Self {
        Self { inner }
    }

    /// 获取原始 __m128（仅 x86/x86_64）
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[inline]
    pub fn as_raw(self) -> __m128 {
        self.inner
    }
}
