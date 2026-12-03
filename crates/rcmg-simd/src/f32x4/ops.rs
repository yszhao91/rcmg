//! 四路浮点标准算术运算符。
use super::*;

// 实现标准运算符 trait
impl core::ops::Add for F32x4 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_add_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    self.inner[0] + rhs.inner[0],
                    self.inner[1] + rhs.inner[1],
                    self.inner[2] + rhs.inner[2],
                    self.inner[3] + rhs.inner[3],
                ],
            }
        }
    }
}

impl core::ops::Sub for F32x4 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_sub_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    self.inner[0] - rhs.inner[0],
                    self.inner[1] - rhs.inner[1],
                    self.inner[2] - rhs.inner[2],
                    self.inner[3] - rhs.inner[3],
                ],
            }
        }
    }
}

impl core::ops::Mul for F32x4 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_mul_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    self.inner[0] * rhs.inner[0],
                    self.inner[1] * rhs.inner[1],
                    self.inner[2] * rhs.inner[2],
                    self.inner[3] * rhs.inner[3],
                ],
            }
        }
    }
}

impl core::ops::Div for F32x4 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_div_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [
                    self.inner[0] / rhs.inner[0],
                    self.inner[1] / rhs.inner[1],
                    self.inner[2] / rhs.inner[2],
                    self.inner[3] / rhs.inner[3],
                ],
            }
        }
    }
}
