//! 三角函数特征

/// 三角函数特征
///
/// 提供标准三角函数和反三角函数。
///
/// # 示例
///
/// ```
/// use rcmg_scalar::Trig;
///
/// let x = std::f64::consts::PI / 4.0;
/// let y = x.sin();
/// assert!((y - 0.7071067811865476).abs() < 1e-10);
/// ```
pub trait Trig {
    /// 正弦函数
    fn sin(self) -> Self;

    /// 余弦函数
    fn cos(self) -> Self;

    /// 正切函数
    fn tan(self) -> Self;

    /// 反正弦函数（返回值范围：[-π/2, π/2]）
    fn asin(self) -> Self;

    /// 反余弦函数（返回值范围：[0, π]）
    fn acos(self) -> Self;

    /// 反正切函数（返回值范围：[-π/2, π/2]）
    fn atan(self) -> Self;

    /// 两参数反正切函数（返回值范围：[-π, π]）
    ///
    /// 计算 atan(self / x)，但能正确处理符号和象限。
    fn atan2(self, x: Self) -> Self;

    /// 双曲正弦函数
    fn sinh(self) -> Self;

    /// 双曲余弦函数
    fn cosh(self) -> Self;

    /// 双曲正切函数
    fn tanh(self) -> Self;

    /// 反双曲正弦函数
    fn asinh(self) -> Self;

    /// 反双曲余弦函数
    fn acosh(self) -> Self;

    /// 反双曲正切函数
    fn atanh(self) -> Self;
}

impl Trig for f32 {
    #[inline]
    fn sin(self) -> Self {
        libm::sinf(self)
    }

    #[inline]
    fn cos(self) -> Self {
        libm::cosf(self)
    }

    #[inline]
    fn tan(self) -> Self {
        libm::tanf(self)
    }

    #[inline]
    fn asin(self) -> Self {
        libm::asinf(self)
    }

    #[inline]
    fn acos(self) -> Self {
        libm::acosf(self)
    }

    #[inline]
    fn atan(self) -> Self {
        libm::atanf(self)
    }

    #[inline]
    fn atan2(self, x: Self) -> Self {
        libm::atan2f(self, x)
    }

    #[inline]
    fn sinh(self) -> Self {
        libm::sinhf(self)
    }

    #[inline]
    fn cosh(self) -> Self {
        libm::coshf(self)
    }

    #[inline]
    fn tanh(self) -> Self {
        libm::tanhf(self)
    }

    #[inline]
    fn asinh(self) -> Self {
        libm::asinhf(self)
    }

    #[inline]
    fn acosh(self) -> Self {
        libm::acoshf(self)
    }

    #[inline]
    fn atanh(self) -> Self {
        libm::atanhf(self)
    }
}

impl Trig for f64 {
    #[inline]
    fn sin(self) -> Self {
        libm::sin(self)
    }

    #[inline]
    fn cos(self) -> Self {
        libm::cos(self)
    }

    #[inline]
    fn tan(self) -> Self {
        libm::tan(self)
    }

    #[inline]
    fn asin(self) -> Self {
        libm::asin(self)
    }

    #[inline]
    fn acos(self) -> Self {
        libm::acos(self)
    }

    #[inline]
    fn atan(self) -> Self {
        libm::atan(self)
    }

    #[inline]
    fn atan2(self, x: Self) -> Self {
        libm::atan2(self, x)
    }

    #[inline]
    fn sinh(self) -> Self {
        libm::sinh(self)
    }

    #[inline]
    fn cosh(self) -> Self {
        libm::cosh(self)
    }

    #[inline]
    fn tanh(self) -> Self {
        libm::tanh(self)
    }

    #[inline]
    fn asinh(self) -> Self {
        libm::asinh(self)
    }

    #[inline]
    fn acosh(self) -> Self {
        libm::acosh(self)
    }

    #[inline]
    fn atanh(self) -> Self {
        libm::atanh(self)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sin_cos() {
        let x = core::f64::consts::PI / 4.0;
        assert!((x.sin() - core::f64::consts::FRAC_1_SQRT_2).abs() < 1e-10);
        assert!((x.cos() - core::f64::consts::FRAC_1_SQRT_2).abs() < 1e-10);
    }

    #[test]
    fn test_tan() {
        let x = core::f64::consts::PI / 4.0;
        assert!((x.tan() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_asin_acos() {
        let x = 0.5_f64;
        assert!((x.asin() - core::f64::consts::PI / 6.0).abs() < 1e-10);
        assert!((x.acos() - core::f64::consts::PI / 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_atan() {
        let x = 1.0_f64;
        assert!((x.atan() - core::f64::consts::PI / 4.0).abs() < 1e-10);
    }

    #[test]
    fn test_atan2() {
        let y = 1.0_f64;
        let x = 1.0_f64;
        assert!((y.atan2(x) - core::f64::consts::PI / 4.0).abs() < 1e-10);
    }

    #[test]
    fn test_sinh_cosh() {
        let x = 1.0_f64;
        assert!((x.sinh() - 1.1752011936438014).abs() < 1e-10);
        assert!((x.cosh() - 1.5430806348152437).abs() < 1e-10);
    }

    #[test]
    fn test_tanh() {
        let x = 1.0_f64;
        assert!((x.tanh() - 0.7615941559557649).abs() < 1e-10);
    }
}
