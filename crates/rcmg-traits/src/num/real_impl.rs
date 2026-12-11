//! 实数解析函数的唯一基础后端；std走原同精度本机入口，no_std复用libm。
use super::DifferentiableScalar;

macro_rules! real_scalar {
    ($t:ty, $sin:ident, $cos:ident, $atan2:ident, $sqrt:ident, $sinh:ident, $cosh:ident) => {
        impl DifferentiableScalar for $t {
            #[inline]
            fn constant(value: f64) -> Self {
                value as Self
            }
            #[inline]
            fn value(&self) -> f64 {
                *self as f64
            }
            #[inline]
            fn has_differentials(&self) -> bool {
                false
            }
            #[inline]
            fn midpoint(self, other: Self) -> Self {
                (self as f64).midpoint(other as f64) as Self
            }
            #[inline]
            fn precision_bits() -> u32 {
                <$t>::MANTISSA_DIGITS
            }
            #[inline]
            fn abs_value(self) -> Self {
                <$t>::abs(self)
            }
            #[inline]
            fn rem_euclid(self, modulus: Self) -> Self {
                let remainder = self % modulus;
                if remainder < 0.0 {
                    remainder + modulus.abs()
                } else {
                    remainder
                }
            }
            #[inline]
            fn sin(self) -> Self {
                #[cfg(feature = "std")]
                {
                    <$t>::sin(self)
                }
                #[cfg(not(feature = "std"))]
                {
                    libm::$sin(self)
                }
            }
            #[inline]
            fn cos(self) -> Self {
                #[cfg(feature = "std")]
                {
                    <$t>::cos(self)
                }
                #[cfg(not(feature = "std"))]
                {
                    libm::$cos(self)
                }
            }
            #[inline]
            fn atan2(self, other: Self) -> Self {
                #[cfg(feature = "std")]
                {
                    <$t>::atan2(self, other)
                }
                #[cfg(not(feature = "std"))]
                {
                    libm::$atan2(self, other)
                }
            }
            #[inline]
            fn sqrt(self) -> Self {
                #[cfg(feature = "std")]
                {
                    <$t>::sqrt(self)
                }
                #[cfg(not(feature = "std"))]
                {
                    libm::$sqrt(self)
                }
            }
            #[inline]
            fn sinh(self) -> Self {
                #[cfg(feature = "std")]
                {
                    <$t>::sinh(self)
                }
                #[cfg(not(feature = "std"))]
                {
                    libm::$sinh(self)
                }
            }
            #[inline]
            fn cosh(self) -> Self {
                #[cfg(feature = "std")]
                {
                    <$t>::cosh(self)
                }
                #[cfg(not(feature = "std"))]
                {
                    libm::$cosh(self)
                }
            }
        }
    };
}
real_scalar!(f32, sinf, cosf, atan2f, sqrtf, sinhf, coshf);
real_scalar!(f64, sin, cos, atan2, sqrt, sinh, cosh);
