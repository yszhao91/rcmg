//! 根函数特征

/// 根函数特征
///
/// 提供平方根、立方根等根函数。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::Root;
///
/// let x = 4.0_f64;
/// let y = x.sqrt();
/// assert!((y - 2.0).abs() < 1e-10);
/// ```
pub trait Root {
    /// 平方根 √x
    fn sqrt(self) -> Self;

    /// 立方根 ∛x
    fn cbrt(self) -> Self;

    /// 平方根倒数 1/√x
    fn rsqrt(self) -> Self;

    /// 斜边长度 √(x² + y²)
    fn hypot(self, y: Self) -> Self;
}

impl Root for f32 {
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }

    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrtf(self)
    }

    #[inline]
    fn rsqrt(self) -> Self {
        1.0 / libm::sqrtf(self)
    }

    #[inline]
    fn hypot(self, y: Self) -> Self {
        libm::hypotf(self, y)
    }
}

impl Root for f64 {
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }

    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrt(self)
    }

    #[inline]
    fn rsqrt(self) -> Self {
        1.0 / libm::sqrt(self)
    }

    #[inline]
    fn hypot(self, y: Self) -> Self {
        libm::hypot(self, y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sqrt() {
        let x = 4.0_f64;
        assert!((x.sqrt() - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_cbrt() {
        let x = 8.0_f64;
        assert!((x.cbrt() - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_rsqrt() {
        let x = 4.0_f64;
        assert!((x.rsqrt() - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_hypot() {
        let x = 3.0_f64;
        let y = 4.0_f64;
        assert!((x.hypot(y) - 5.0).abs() < 1e-10);
    }
}
