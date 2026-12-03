//! 统一标量接口
//!
//! 提供统一的标量类型 trait，用于泛型数学计算。

use crate::{ExpLog, Root, Round, Sign, Trig};

/// 标量类型 trait
///
/// 统一的标量接口，组合了所有数学函数特征。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::Scalar;
///
/// fn compute<T: Scalar>(x: T) -> T {
///     x.sin() + x.sqrt()
/// }
///
/// let result = compute(2.0_f64);
/// ```
pub trait Scalar:
    Copy
    + PartialEq
    + PartialOrd
    + Trig
    + ExpLog
    + Root
    + Round
    + Sign
    + core::ops::Add<Output = Self>
    + core::ops::Sub<Output = Self>
    + core::ops::Mul<Output = Self>
    + core::ops::Div<Output = Self>
    + core::ops::Neg<Output = Self>
{
    /// 零值常量
    const ZERO: Self;

    /// 单位值常量
    const ONE: Self;

    /// 二值常量
    const TWO: Self;

    /// π 常量
    const PI: Self;

    /// 2π 常量
    const TAU: Self;

    /// e 常量（自然对数的底）
    const E: Self;

    /// 从 f64 转换
    fn from_f64(value: f64) -> Self;

    /// 转换为 f64
    fn to_f64(self) -> f64;

    /// 判断是否为 NaN
    fn is_nan(self) -> bool;

    /// 判断是否为无穷大
    fn is_infinite(self) -> bool;

    /// 判断是否为有限值
    fn is_finite(self) -> bool;

    /// 最小值
    fn min(self, other: Self) -> Self;

    /// 最大值
    fn max(self, other: Self) -> Self;

    /// 限制在范围内
    fn clamp(self, min: Self, max: Self) -> Self;
}

impl Scalar for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const PI: Self = core::f32::consts::PI;
    const TAU: Self = core::f32::consts::TAU;
    const E: Self = core::f32::consts::E;

    #[inline]
    fn from_f64(value: f64) -> Self {
        value as f32
    }

    #[inline]
    fn to_f64(self) -> f64 {
        self as f64
    }

    #[inline]
    fn is_nan(self) -> bool {
        self.is_nan()
    }

    #[inline]
    fn is_infinite(self) -> bool {
        self.is_infinite()
    }

    #[inline]
    fn is_finite(self) -> bool {
        self.is_finite()
    }

    #[inline]
    fn min(self, other: Self) -> Self {
        if self < other { self } else { other }
    }

    #[inline]
    fn max(self, other: Self) -> Self {
        if self > other { self } else { other }
    }

    #[inline]
    fn clamp(self, min: Self, max: Self) -> Self {
        if self < min {
            min
        } else if self > max {
            max
        } else {
            self
        }
    }
}

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const PI: Self = core::f64::consts::PI;
    const TAU: Self = core::f64::consts::TAU;
    const E: Self = core::f64::consts::E;

    #[inline]
    fn from_f64(value: f64) -> Self {
        value
    }

    #[inline]
    fn to_f64(self) -> f64 {
        self
    }

    #[inline]
    fn is_nan(self) -> bool {
        self.is_nan()
    }

    #[inline]
    fn is_infinite(self) -> bool {
        self.is_infinite()
    }

    #[inline]
    fn is_finite(self) -> bool {
        self.is_finite()
    }

    #[inline]
    fn min(self, other: Self) -> Self {
        if self < other { self } else { other }
    }

    #[inline]
    fn max(self, other: Self) -> Self {
        if self > other { self } else { other }
    }

    #[inline]
    fn clamp(self, min: Self, max: Self) -> Self {
        if self < min {
            min
        } else if self > max {
            max
        } else {
            self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert_eq!(f64::ZERO, 0.0);
        assert_eq!(f64::ONE, 1.0);
        assert_eq!(f64::TWO, 2.0);
        assert!((f64::PI - core::f64::consts::PI).abs() < 1e-10);
        assert!((f64::E - core::f64::consts::E).abs() < 1e-10);
    }

    #[test]
    fn test_from_to_f64() {
        let x = 3.5_f64;
        assert_eq!(f64::from_f64(x), x);
        assert_eq!(x.to_f64(), x);

        let y = 3.5_f32;
        assert!((f32::from_f64(3.5) - y).abs() < 1e-6);
    }

    #[test]
    fn test_is_nan() {
        assert!(f64::NAN.is_nan());
        assert!(!1.0_f64.is_nan());
    }

    #[test]
    fn test_is_infinite() {
        assert!(f64::INFINITY.is_infinite());
        assert!(f64::NEG_INFINITY.is_infinite());
        assert!(!1.0_f64.is_infinite());
    }

    #[test]
    fn test_is_finite() {
        assert!(1.0_f64.is_finite());
        assert!(!f64::INFINITY.is_finite());
        assert!(!f64::NAN.is_finite());
    }

    #[test]
    fn test_min_max() {
        assert_eq!(1.0_f64.min(2.0), 1.0);
        assert_eq!(1.0_f64.max(2.0), 2.0);
    }

    #[test]
    fn test_clamp() {
        assert_eq!(5.0_f64.clamp(0.0, 10.0), 5.0);
        assert_eq!((-5.0_f64).clamp(0.0, 10.0), 0.0);
        assert_eq!(15.0_f64.clamp(0.0, 10.0), 10.0);
    }

    #[test]
    fn test_generic_function() {
        fn compute<T: Scalar>(x: T) -> T {
            x * T::TWO + T::ONE
        }

        assert_eq!(compute(3.0_f64), 7.0);
        assert_eq!(compute(3.0_f32), 7.0);
    }
}
