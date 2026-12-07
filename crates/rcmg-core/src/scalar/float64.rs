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
    fn from_f64(v: f64) -> Self {
        v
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

mod operations;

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
