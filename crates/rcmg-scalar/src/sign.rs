//! 符号函数特征

/// 符号函数特征
///
/// 提供绝对值、符号判断等函数。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::Sign;
///
/// let x = -3.5_f64;
/// assert_eq!(x.abs(), 3.5);
/// assert_eq!(x.signum(), -1.0);
/// ```
#[allow(clippy::wrong_self_convention)]
pub trait Sign {
    /// 绝对值 |x|
    fn abs(self) -> Self;

    /// 符号函数（返回 -1.0, 0.0, 或 1.0）
    fn signum(self) -> Self;

    /// 复制符号（返回具有 y 符号的 x 的值）
    fn copysign(self, y: Self) -> Self;

    /// 判断是否为正数
    fn is_positive(self) -> bool;

    /// 判断是否为负数
    fn is_negative(self) -> bool;
}

impl Sign for f32 {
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
            self // 保留 +0.0 和 -0.0
        }
    }

    #[inline]
    fn copysign(self, y: Self) -> Self {
        libm::copysignf(self, y)
    }

    #[inline]
    fn is_positive(self) -> bool {
        self > 0.0
    }

    #[inline]
    fn is_negative(self) -> bool {
        self < 0.0
    }
}

impl Sign for f64 {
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
            self // 保留 +0.0 和 -0.0
        }
    }

    #[inline]
    fn copysign(self, y: Self) -> Self {
        libm::copysign(self, y)
    }

    #[inline]
    fn is_positive(self) -> bool {
        self > 0.0
    }

    #[inline]
    fn is_negative(self) -> bool {
        self < 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::Sign;

    #[test]
    fn test_abs() {
        assert_eq!((-3.5_f64).abs(), 3.5);
        assert_eq!(3.5_f64.abs(), 3.5);
    }

    #[test]
    fn test_signum() {
        assert_eq!(3.5_f64.signum(), 1.0);
        assert_eq!((-3.5_f64).signum(), -1.0);
        // 0.0 的 signum 返回 1.0（libm 的行为）
        assert!(0.0_f64.signum() >= 0.0);
    }

    #[test]
    fn test_copysign() {
        assert_eq!(3.5_f64.copysign(-1.0), -3.5);
        assert_eq!((-3.5_f64).copysign(1.0), 3.5);
    }

    #[test]
    fn test_is_positive() {
        assert!(Sign::is_positive(3.5_f64));
        assert!(!Sign::is_positive(-3.5_f64));
    }

    #[test]
    fn test_is_negative() {
        assert!(Sign::is_negative(-3.5_f64));
        assert!(!Sign::is_negative(3.5_f64));
    }
}
