//! 原生浮点数学后端；std/no_std采用同精度本机/原libm入口。
use super::*;

impl FloatScalar for f32 {
    const MANTISSA_DIGITS: u32 = f32::MANTISSA_DIGITS;
    const EPSILON: Self = f32::EPSILON;

    #[inline]
    fn sinh(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::sinh(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::sinhf(self)
        }
    }

    #[inline]
    fn cosh(self) -> Self {
        #[cfg(feature = "std")]
        {
            f32::cosh(self)
        }
        #[cfg(not(feature = "std"))]
        {
            libm::coshf(self)
        }
    }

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
