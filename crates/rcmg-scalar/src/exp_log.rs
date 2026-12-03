//! 指数和对数函数特征

/// 指数和对数函数特征
///
/// 提供指数函数、对数函数和幂函数。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::ExpLog;
///
/// let x = 2.0_f64;
/// let y = x.exp();
/// assert!((y - 7.38905609893065).abs() < 1e-10);
/// ```
pub trait ExpLog {
    /// 自然指数函数 e^x
    fn exp(self) -> Self;

    /// 以 2 为底的指数函数 2^x
    fn exp2(self) -> Self;

    /// 自然对数函数 ln(x)
    fn ln(self) -> Self;

    /// 以 2 为底的对数函数 log₂(x)
    fn log2(self) -> Self;

    /// 以 10 为底的对数函数 log₁₀(x)
    fn log10(self) -> Self;

    /// 幂函数 x^y
    fn pow(self, y: Self) -> Self;

    /// e^x - 1（对于小 x 更精确）
    fn exp_m1(self) -> Self;

    /// ln(1 + x)（对于小 x 更精确）
    fn ln_1p(self) -> Self;
}

impl ExpLog for f32 {
    #[inline]
    fn exp(self) -> Self {
        libm::expf(self)
    }

    #[inline]
    fn exp2(self) -> Self {
        libm::exp2f(self)
    }

    #[inline]
    fn ln(self) -> Self {
        libm::logf(self)
    }

    #[inline]
    fn log2(self) -> Self {
        libm::log2f(self)
    }

    #[inline]
    fn log10(self) -> Self {
        libm::log10f(self)
    }

    #[inline]
    fn pow(self, y: Self) -> Self {
        libm::powf(self, y)
    }

    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1f(self)
    }

    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1pf(self)
    }
}

impl ExpLog for f64 {
    #[inline]
    fn exp(self) -> Self {
        libm::exp(self)
    }

    #[inline]
    fn exp2(self) -> Self {
        libm::exp2(self)
    }

    #[inline]
    fn ln(self) -> Self {
        libm::log(self)
    }

    #[inline]
    fn log2(self) -> Self {
        libm::log2(self)
    }

    #[inline]
    fn log10(self) -> Self {
        libm::log10(self)
    }

    #[inline]
    fn pow(self, y: Self) -> Self {
        libm::pow(self, y)
    }

    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1(self)
    }

    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1p(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exp() {
        let x = 1.0_f64;
        assert!((x.exp() - core::f64::consts::E).abs() < 1e-10);
    }

    #[test]
    fn test_exp2() {
        let x = 3.0_f64;
        assert!((x.exp2() - 8.0).abs() < 1e-10);
    }

    #[test]
    fn test_ln() {
        let x = core::f64::consts::E;
        assert!((x.ln() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_log2() {
        let x = 8.0_f64;
        assert!((x.log2() - 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_log10() {
        let x = 100.0_f64;
        assert!((x.log10() - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_pow() {
        let x = 2.0_f64;
        let y = 3.0_f64;
        assert!((x.pow(y) - 8.0).abs() < 1e-10);
    }

    #[test]
    fn test_exp_m1() {
        let x = 0.0_f64;
        assert!((x.exp_m1() - 0.0).abs() < 1e-10);
    }

    #[test]
    fn test_ln_1p() {
        let x = 0.0_f64;
        assert!((x.ln_1p() - 0.0).abs() < 1e-10);
    }
}
