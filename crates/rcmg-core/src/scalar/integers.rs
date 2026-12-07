//! 原标量实现正文；数值与std/no_std分支保持。
use super::*;

// ============================================================================
// 整数实现（宏生成）
// ============================================================================

macro_rules! impl_scalar_int {
    ($t:ty) => {
        impl Scalar for $t {
            const ZERO: Self = 0;
            const ONE: Self = 1;

            #[inline]
            fn from_f32(v: f32) -> Self {
                v as $t
            }

            #[inline]
            fn from_f64(v: f64) -> Self {
                v as $t
            }

            #[inline]
            fn abs(self) -> Self {
                <$t>::abs(self)
            }

            #[inline]
            fn min(self, other: Self) -> Self {
                Ord::min(self, other)
            }

            #[inline]
            fn max(self, other: Self) -> Self {
                Ord::max(self, other)
            }

            #[inline]
            fn clamp(self, min: Self, max: Self) -> Self {
                Ord::clamp(self, min, max)
            }
        }

        impl SignedScalar for $t {
            #[inline]
            fn neg(self) -> Self {
                -self
            }

            #[inline]
            fn signum(self) -> Self {
                <$t>::signum(self)
            }
        }
    };
}

macro_rules! impl_scalar_uint {
    ($t:ty) => {
        impl Scalar for $t {
            const ZERO: Self = 0;
            const ONE: Self = 1;

            #[inline]
            fn from_f32(v: f32) -> Self {
                v as $t
            }

            #[inline]
            fn from_f64(v: f64) -> Self {
                v as $t
            }

            #[inline]
            fn abs(self) -> Self {
                self
            }

            #[inline]
            fn min(self, other: Self) -> Self {
                Ord::min(self, other)
            }

            #[inline]
            fn max(self, other: Self) -> Self {
                Ord::max(self, other)
            }

            #[inline]
            fn clamp(self, min: Self, max: Self) -> Self {
                Ord::clamp(self, min, max)
            }
        }
    };
}

// 有符号整数
impl_scalar_int!(i8);
impl_scalar_int!(i16);
impl_scalar_int!(i32);
impl_scalar_int!(i64);

// 无符号整数
impl_scalar_uint!(u8);
impl_scalar_uint!(u16);
impl_scalar_uint!(u32);
impl_scalar_uint!(u64);
