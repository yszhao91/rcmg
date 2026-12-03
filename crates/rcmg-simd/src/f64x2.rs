//! 两路双精度向量；原生 intrinsic 与标量回退保持原选择。
#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

/// 2 个 f64 的 SIMD 向量（128-bit）
///
/// # 用途
/// - CAD/工程场景的高精度计算
/// - 数值分析
/// - 科学计算
#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct F64x2 {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    inner: __m128d,
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    inner: [f64; 2],
}

impl F64x2 {
    /// 创建新的 f64 SIMD 向量
    #[inline]
    pub fn new(x: f64, y: f64) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_set_pd(y, x),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self { inner: [x, y] }
        }
    }

    /// 创建所有元素相同的向量
    #[inline]
    pub fn splat(value: f64) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_set1_pd(value),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self { inner: [value; 2] }
        }
    }

    /// 点积（返回标量）
    #[inline]
    pub fn dot(self, rhs: Self) -> f64 {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            let mul = _mm_mul_pd(self.inner, rhs.inner);
            let shuf = _mm_shuffle_pd(mul, mul, 0b01);
            let sum = _mm_add_pd(mul, shuf);
            _mm_cvtsd_f64(sum)
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner[0] * rhs.inner[0] + self.inner[1] * rhs.inner[1]
        }
    }

    /// 平方根
    #[inline]
    pub fn sqrt(self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_sqrt_pd(self.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    crate::scalar_math::sqrt(self.inner[0]),
                    crate::scalar_math::sqrt(self.inner[1]),
                ],
            }
        }
    }

    /// 平方根倒数
    #[inline]
    pub fn rsqrt(self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            let sqrt = _mm_sqrt_pd(self.inner);
            let one = _mm_set1_pd(1.0);
            Self {
                inner: _mm_div_pd(one, sqrt),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    1.0 / crate::scalar_math::sqrt(self.inner[0]),
                    1.0 / crate::scalar_math::sqrt(self.inner[1]),
                ],
            }
        }
    }

    /// 提取第 i 个元素
    #[inline]
    pub fn extract(self, index: usize) -> f64 {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            match index {
                0 => _mm_cvtsd_f64(self.inner),
                1 => _mm_cvtsd_f64(_mm_shuffle_pd(self.inner, self.inner, 0b01)),
                _ => _mm_cvtsd_f64(_mm_shuffle_pd(self.inner, self.inner, 0b01)),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner[index]
        }
    }

    /// 转换为数组
    #[inline]
    pub fn to_array(self) -> [f64; 2] {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            let mut result = [0.0; 2];
            _mm_storeu_pd(result.as_mut_ptr(), self.inner);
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
                inner: _mm_add_pd(_mm_mul_pd(self.inner, a.inner), b.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    self.inner[0] * a.inner[0] + b.inner[0],
                    self.inner[1] * a.inner[1] + b.inner[1],
                ],
            }
        }
    }

    /// 融合乘加的别名
    #[inline]
    pub fn fmadd(self, a: Self, b: Self) -> Self {
        self.mul_add(a, b)
    }

    /// 从原始 __m128d 创建（仅 x86/x86_64）
    ///
    /// # Safety
    ///
    /// 调用者必须确保 `inner` 是有效的 __m128d 值。
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[inline]
    pub unsafe fn from_raw(inner: __m128d) -> Self {
        Self { inner }
    }

    /// 获取原始 __m128d（仅 x86/x86_64）
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[inline]
    pub fn as_raw(self) -> __m128d {
        self.inner
    }
}

impl core::ops::Add for F64x2 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_add_pd(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [self.inner[0] + rhs.inner[0], self.inner[1] + rhs.inner[1]],
            }
        }
    }
}

impl core::ops::Sub for F64x2 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_sub_pd(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [self.inner[0] - rhs.inner[0], self.inner[1] - rhs.inner[1]],
            }
        }
    }
}

impl core::ops::Mul for F64x2 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_mul_pd(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [self.inner[0] * rhs.inner[0], self.inner[1] * rhs.inner[1]],
            }
        }
    }
}

impl core::ops::Div for F64x2 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_div_pd(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [self.inner[0] / rhs.inner[0], self.inner[1] / rhs.inner[1]],
            }
        }
    }
}
