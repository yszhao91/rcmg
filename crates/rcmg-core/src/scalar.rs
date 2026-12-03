//! 标量类型抽象
//!
//! 定义了数学运算所需的标量类型 trait。

use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Sub};

/// 标量类型抽象
///
/// 所有可以作为向量/矩阵元素的类型都必须实现此 trait。
///
/// # 要求
///
/// - `Copy + Clone`：可复制
/// - `PartialEq + PartialOrd`：可比较
/// - `Default`：有默认值
/// - `Debug`：可调试打印
///
/// # 实现类型
///
/// - `f32`, `f64`（浮点数）
/// - `i8`, `i16`, `i32`, `i64`（有符号整数）
/// - `u8`, `u16`, `u32`, `u64`（无符号整数）
pub trait Scalar:
    Copy
    + Clone
    + PartialEq
    + PartialOrd
    + Default
    + Debug
    + 'static
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
{
    /// 零值
    const ZERO: Self;

    /// 单位值
    const ONE: Self;

    /// 返回零值
    #[inline]
    fn zero() -> Self {
        Self::ZERO
    }

    /// 返回单位值
    #[inline]
    fn one() -> Self {
        Self::ONE
    }

    /// 从 f32 转换（用于常量）
    fn from_f32(v: f32) -> Self;

    /// 绝对值
    fn abs(self) -> Self;

    /// 最小值
    fn min(self, other: Self) -> Self;

    /// 最大值
    fn max(self, other: Self) -> Self;

    /// 限制在范围内
    fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }
}

/// 浮点数标量（支持超越函数）
///
/// 浮点数类型（f32, f64）需要实现此 trait。
pub trait FloatScalar: Scalar {
    /// 平方根
    fn sqrt(self) -> Self;

    /// 正弦
    fn sin(self) -> Self;

    /// 余弦
    fn cos(self) -> Self;

    /// 同时计算正弦和余弦
    fn sin_cos(self) -> (Self, Self);

    /// 正切
    fn tan(self) -> Self;

    /// 反正弦
    fn asin(self) -> Self;

    /// 反余弦
    fn acos(self) -> Self;

    /// 反正切
    fn atan(self) -> Self;

    /// 两参数反正切
    fn atan2(self, other: Self) -> Self;

    /// 向下取整
    fn floor(self) -> Self;

    /// 向上取整
    fn ceil(self) -> Self;

    /// 四舍五入
    fn round(self) -> Self;

    /// 整数幂
    fn powi(self, n: i32) -> Self;

    /// 浮点数幂
    fn powf(self, n: Self) -> Self;

    /// 自然指数
    fn exp(self) -> Self;

    /// 自然对数
    fn ln(self) -> Self;

    /// 以 2 为底的对数
    fn log2(self) -> Self;

    /// 以 10 为底的对数
    fn log10(self) -> Self;

    /// 融合乘加（a * b + c）
    fn mul_add(self, a: Self, b: Self) -> Self;
}

/// 有符号标量
///
/// 有符号类型（f32, f64, i8, i16, i32, i64）需要实现此 trait。
pub trait SignedScalar: Scalar {
    /// 取反
    fn neg(self) -> Self;

    /// 符号函数（-1, 0, 1）
    fn signum(self) -> Self;
}

// ============================================================================
// f32 实现
// ============================================================================

impl Scalar for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;

    #[inline]
    fn from_f32(v: f32) -> Self {
        v
    }

    #[inline]
    fn abs(self) -> Self {
        f32::abs(self)
    }

    #[inline]
    fn min(self, other: Self) -> Self {
        f32::min(self, other)
    }

    #[inline]
    fn max(self, other: Self) -> Self {
        f32::max(self, other)
    }

    #[inline]
    fn clamp(self, min: Self, max: Self) -> Self {
        f32::clamp(self, min, max)
    }
}

impl FloatScalar for f32 {
    #[inline]
    fn sqrt(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::sqrt(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::sqrtf(self)
        }
    }

    #[inline]
    fn sin(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::sin(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::sinf(self)
        }
    }

    #[inline]
    fn cos(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::cos(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::cosf(self)
        }
    }

    #[inline]
    fn sin_cos(self) -> (Self, Self) {
        #[cfg(feature = "std")]
        {
            f32::sin_cos(self)
        }
        #[cfg(not(feature = "std"))]
        {
            (libm::sinf(self), libm::cosf(self))
        }
    }

    #[inline]
    fn tan(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::tan(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::tanf(self)
        }
    }

    #[inline]
    fn asin(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::asin(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::asinf(self)
        }
    }

    #[inline]
    fn acos(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::acos(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::acosf(self)
        }
    }

    #[inline]
    fn atan(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::atan(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::atanf(self)
        }
    }

    #[inline]
    fn atan2(self, other: Self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::atan2(self, other)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::atan2f(self, other)
        }
    }

    #[inline]
    fn floor(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::floor(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::floorf(self)
        }
    }

    #[inline]
    fn ceil(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::ceil(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::ceilf(self)
        }
    }

    #[inline]
    fn round(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::round(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::roundf(self)
        }
    }

    #[inline]
    fn powi(self, n: i32) -> Self {
        #[cfg(feature = "std")]
        {
            f32::powi(self, n)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::powf(self, n as f32)
        }
    }

    #[inline]
    fn powf(self, n: Self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::powf(self, n)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::powf(self, n)
        }
    }

    #[inline]
    fn exp(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::exp(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::expf(self)
        }
    }

    #[inline]
    fn ln(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::ln(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::logf(self)
        }
    }

    #[inline]
    fn log2(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::log2(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::log2f(self)
        }
    }

    #[inline]
    fn log10(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::log10(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::log10f(self)
        }
    }

    #[inline]
    fn mul_add(self, a: Self, b: Self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::mul_add(self, a, b)
        }
        #[cfg(not(feature = "std"))]
        {
            self * a + b
        }
    }
}

impl SignedScalar for f32 {
    #[inline]
    fn neg(self) -> Self {
        -self
    }

    #[inline]
    fn signum(self) -> Self {
        f32::signum(self)
    }
}

// ============================================================================
// f64 实现
// ============================================================================

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;

    #[inline]
    fn from_f32(v: f32) -> Self {
        v as f64
    }

    #[inline]
    fn abs(self) -> Self {
        f64::abs(self)
    }

    #[inline]
    fn min(self, other: Self) -> Self {
        f64::min(self, other)
    }

    #[inline]
    fn max(self, other: Self) -> Self {
        f64::max(self, other)
    }

    #[inline]
    fn clamp(self, min: Self, max: Self) -> Self {
        f64::clamp(self, min, max)
    }
}

impl FloatScalar for f64 {
    #[inline]
    fn sqrt(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::sqrt(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::sqrt(self)
        }
    }

    #[inline]
    fn sin(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::sin(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::sin(self)
        }
    }

    #[inline]
    fn cos(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::cos(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::cos(self)
        }
    }

    #[inline]
    fn sin_cos(self) -> (Self, Self) {
        #[cfg(feature = "std")]
        {
            f64::sin_cos(self)
        }
        #[cfg(not(feature = "std"))]
        {
            (libm::sin(self), libm::cos(self))
        }
    }

    #[inline]
    fn tan(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::tan(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::tan(self)
        }
    }

    #[inline]
    fn asin(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::asin(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::asin(self)
        }
    }

    #[inline]
    fn acos(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::acos(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::acos(self)
        }
    }

    #[inline]
    fn atan(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::atan(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::atan(self)
        }
    }

    #[inline]
    fn atan2(self, other: Self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::atan2(self, other)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::atan2(self, other)
        }
    }

    #[inline]
    fn floor(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::floor(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::floor(self)
        }
    }

    #[inline]
    fn ceil(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::ceil(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::ceil(self)
        }
    }

    #[inline]
    fn round(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::round(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::round(self)
        }
    }

    #[inline]
    fn powi(self, n: i32) -> Self {
        #[cfg(feature = "std")]
        {
            f64::powi(self, n)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::pow(self, n as f64)
        }
    }

    #[inline]
    fn powf(self, n: Self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::powf(self, n)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::pow(self, n)
        }
    }

    #[inline]
    fn exp(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::exp(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::exp(self)
        }
    }

    #[inline]
    fn ln(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::ln(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::log(self)
        }
    }

    #[inline]
    fn log2(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::log2(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::log2(self)
        }
    }

    #[inline]
    fn log10(self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::log10(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::log10(self)
        }
    }

    #[inline]
    fn mul_add(self, a: Self, b: Self) -> Self {
        #[cfg(feature = "std")]
        {
            f64::mul_add(self, a, b)
        }
        #[cfg(not(feature = "std"))]
        {
            self * a + b
        }
    }
}

impl SignedScalar for f64 {
    #[inline]
    fn neg(self) -> Self {
        -self
    }

    #[inline]
    fn signum(self) -> Self {
        f64::signum(self)
    }
}

// ============================================================================
// 整数实现（宏生成）
// ============================================================================

macro_rules! impl_scalar_int {
    ($t:ty) => {
        impl Scalar for $t {
            const ZERO: Self = 0;
            const ONE: Self = 1;

            #[inline]
            fn from_f32(v: f32) -> Self {
                v as $t
            }

            #[inline]
            fn abs(self) -> Self {
                <$t>::abs(self)
            }

            #[inline]
            fn min(self, other: Self) -> Self {
                Ord::min(self, other)
            }

            #[inline]
            fn max(self, other: Self) -> Self {
                Ord::max(self, other)
            }

            #[inline]
            fn clamp(self, min: Self, max: Self) -> Self {
                Ord::clamp(self, min, max)
            }
        }

        impl SignedScalar for $t {
            #[inline]
            fn neg(self) -> Self {
                -self
            }

            #[inline]
            fn signum(self) -> Self {
                <$t>::signum(self)
            }
        }
    };
}

macro_rules! impl_scalar_uint {
    ($t:ty) => {
        impl Scalar for $t {
            const ZERO: Self = 0;
            const ONE: Self = 1;

            #[inline]
            fn from_f32(v: f32) -> Self {
                v as $t
            }

            #[inline]
            fn abs(self) -> Self {
                self
            }

            #[inline]
            fn min(self, other: Self) -> Self {
                Ord::min(self, other)
            }

            #[inline]
            fn max(self, other: Self) -> Self {
                Ord::max(self, other)
            }

            #[inline]
            fn clamp(self, min: Self, max: Self) -> Self {
                Ord::clamp(self, min, max)
            }
        }
    };
}

// 有符号整数
impl_scalar_int!(i8);
impl_scalar_int!(i16);
impl_scalar_int!(i32);
impl_scalar_int!(i64);

// 无符号整数
impl_scalar_uint!(u8);
impl_scalar_uint!(u16);
impl_scalar_uint!(u32);
impl_scalar_uint!(u64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_f32_scalar() {
        assert_eq!(f32::ZERO, 0.0);
        assert_eq!(f32::ONE, 1.0);
        assert_eq!((-1.0f32).abs(), 1.0);
        assert_eq!(Scalar::min(1.0f32, 2.0), 1.0);
        assert_eq!(Scalar::max(1.0f32, 2.0), 2.0);
        assert_eq!(Scalar::clamp(5.0f32, 1.0, 3.0), 3.0);
    }

    #[test]
    fn test_f32_float() {
        assert_eq!(4.0f32.sqrt(), 2.0);
        assert!((0.0f32.sin()).abs() < 1e-6);
        assert!((0.0f32.cos() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_i32_scalar() {
        assert_eq!(i32::ZERO, 0);
        assert_eq!(i32::ONE, 1);
        assert_eq!((-5i32).abs(), 5);
        assert_eq!(Scalar::min(1i32, 2), 1);
        assert_eq!(Scalar::max(1i32, 2), 2);
        assert_eq!(Scalar::clamp(5i32, 1, 3), 3);
    }
}
