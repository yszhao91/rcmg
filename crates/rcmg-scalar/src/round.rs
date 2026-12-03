//! 舍入函数特征

/// 舍入函数特征
///
/// 提供各种舍入和取整函数。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::Round;
///
/// let x = 3.7_f64;
/// assert_eq!(x.floor(), 3.0);
/// assert_eq!(x.ceil(), 4.0);
/// assert_eq!(x.round(), 4.0);
/// ```
pub trait Round {
    /// 向下取整（floor）
    fn floor(self) -> Self;

    /// 向上取整（ceiling）
    fn ceil(self) -> Self;

    /// 四舍五入（round）
    fn round(self) -> Self;

    /// 向零取整（truncate）
    fn trunc(self) -> Self;

    /// 小数部分
    fn fract(self) -> Self;
}

impl Round for f32 {
    #[inline]
    fn floor(self) -> Self {
        libm::floorf(self)
    }

    #[inline]
    fn ceil(self) -> Self {
        libm::ceilf(self)
    }

    #[inline]
    fn round(self) -> Self {
        libm::roundf(self)
    }

    #[inline]
    fn trunc(self) -> Self {
        libm::truncf(self)
    }

    #[inline]
    fn fract(self) -> Self {
        self - self.trunc()
    }
}

impl Round for f64 {
    #[inline]
    fn floor(self) -> Self {
        libm::floor(self)
    }

    #[inline]
    fn ceil(self) -> Self {
        libm::ceil(self)
    }

    #[inline]
    fn round(self) -> Self {
        libm::round(self)
    }

    #[inline]
    fn trunc(self) -> Self {
        libm::trunc(self)
    }

    #[inline]
    fn fract(self) -> Self {
        self - self.trunc()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_floor() {
        assert_eq!(3.7_f64.floor(), 3.0);
        assert_eq!((-3.7_f64).floor(), -4.0);
    }

    #[test]
    fn test_ceil() {
        assert_eq!(3.3_f64.ceil(), 4.0);
        assert_eq!((-3.3_f64).ceil(), -3.0);
    }

    #[test]
    fn test_round() {
        assert_eq!(3.5_f64.round(), 4.0);
        assert_eq!(3.4_f64.round(), 3.0);
    }

    #[test]
    fn test_trunc() {
        assert_eq!(3.7_f64.trunc(), 3.0);
        assert_eq!((-3.7_f64).trunc(), -3.0);
    }

    #[test]
    fn test_fract() {
        assert!((3.7_f64.fract() - 0.7).abs() < 1e-10);
    }
}
