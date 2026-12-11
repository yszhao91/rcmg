//! 数值 Traits
//!
//! 提供基础的数值类型抽象。

mod constants;
mod differentiable;
mod real_impl;
pub use constants::FloatConstants;
pub use differentiable::DifferentiableScalar;

/// 零元素 trait
///
/// 表示具有加法单位元的类型。
///
/// # 示例
///
/// ```
/// use rcmg_traits::Zero;
///
/// assert_eq!(i32::zero(), 0);
/// assert!(0_i32.is_zero());
/// ```
pub trait Zero {
    /// 返回零元素
    fn zero() -> Self;

    /// 判断是否为零
    fn is_zero(&self) -> bool;
}

/// 单位元素 trait
///
/// 表示具有乘法单位元的类型。
///
/// # 示例
///
/// ```
/// use rcmg_traits::One;
///
/// assert_eq!(i32::one(), 1);
/// assert!(1_i32.is_one());
/// ```
pub trait One {
    /// 返回单位元素
    fn one() -> Self;

    /// 判断是否为单位元素
    fn is_one(&self) -> bool;
}

/// 数值类型 trait
///
/// 组合了 Zero、One 和基本数值操作。
///
/// # 示例
///
/// ```
/// use rcmg_traits::Num;
///
/// fn absolute_value<T: Num>(x: T) -> T {
///     x.abs()
/// }
/// ```
pub trait Num: Zero + One + PartialEq + PartialOrd + Sized {
    /// 绝对值
    fn abs(self) -> Self;

    /// 符号函数（返回 -1, 0, 或 1）
    fn signum(self) -> Self;
}

// 为标准类型实现 Zero

impl Zero for i32 {
    #[inline]
    fn zero() -> Self {
        0
    }

    #[inline]
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl Zero for i64 {
    #[inline]
    fn zero() -> Self {
        0
    }

    #[inline]
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl Zero for f32 {
    #[inline]
    fn zero() -> Self {
        0.0
    }

    #[inline]
    fn is_zero(&self) -> bool {
        *self == 0.0
    }
}

impl Zero for f64 {
    #[inline]
    fn zero() -> Self {
        0.0
    }

    #[inline]
    fn is_zero(&self) -> bool {
        *self == 0.0
    }
}

// 为标准类型实现 One

impl One for i32 {
    #[inline]
    fn one() -> Self {
        1
    }

    #[inline]
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl One for i64 {
    #[inline]
    fn one() -> Self {
        1
    }

    #[inline]
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl One for f32 {
    #[inline]
    fn one() -> Self {
        1.0
    }

    #[inline]
    fn is_one(&self) -> bool {
        *self == 1.0
    }
}

impl One for f64 {
    #[inline]
    fn one() -> Self {
        1.0
    }

    #[inline]
    fn is_one(&self) -> bool {
        *self == 1.0
    }
}

// 为标准类型实现 Num

impl Num for i32 {
    #[inline]
    fn abs(self) -> Self {
        self.abs()
    }

    #[inline]
    fn signum(self) -> Self {
        self.signum()
    }
}

impl Num for i64 {
    #[inline]
    fn abs(self) -> Self {
        self.abs()
    }

    #[inline]
    fn signum(self) -> Self {
        self.signum()
    }
}

impl Num for f32 {
    #[inline]
    fn abs(self) -> Self {
        libm::fabsf(self)
    }

    #[inline]
    fn signum(self) -> Self {
        if self.is_nan() {
            Self::NAN
        } else if self > 0.0 {
            1.0
        } else if self < 0.0 {
            -1.0
        } else {
            self
        }
    }
}

impl Num for f64 {
    #[inline]
    fn abs(self) -> Self {
        libm::fabs(self)
    }

    #[inline]
    fn signum(self) -> Self {
        if self.is_nan() {
            Self::NAN
        } else if self > 0.0 {
            1.0
        } else if self < 0.0 {
            -1.0
        } else {
            self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        assert_eq!(i32::zero(), 0);
        assert_eq!(f64::zero(), 0.0);
        assert!(0_i32.is_zero());
        assert!(0.0_f64.is_zero());
    }

    #[test]
    fn test_one() {
        assert_eq!(i32::one(), 1);
        assert_eq!(f64::one(), 1.0);
        assert!(1_i32.is_one());
        assert!(1.0_f64.is_one());
    }

    #[test]
    fn test_num_abs() {
        assert_eq!((-5_i32).abs(), 5);
        assert_eq!((-3.5_f64).abs(), 3.5);
    }

    #[test]
    fn test_num_signum() {
        assert_eq!(5_i32.signum(), 1);
        assert_eq!((-5_i32).signum(), -1);
        assert_eq!(0_i32.signum(), 0);

        assert_eq!(3.5_f64.signum(), 1.0);
        assert_eq!((-3.5_f64).signum(), -1.0);
    }
}
