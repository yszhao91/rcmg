//! 原标量实现正文；数值与std/no_std分支保持。
use super::*;

// ============================================================================
// f64 实现
// ============================================================================

impl Scalar for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;

    #[inline(always)]
    fn from_f32(v: f32) -> Self {
        v as f64
    }

    #[inline(always)]
    fn abs(self) -> Self {
        f64::abs(self)
    }

    #[inline(always)]
    fn min(self, other: Self) -> Self {
        f64::min(self, other)
    }

    #[inline(always)]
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
