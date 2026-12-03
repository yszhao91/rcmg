//! 四路浮点重排；机械迁移原硬件和标量语义。
use super::*;

impl F32x4 {
    /// 交错低位元素：[a0, a1, a2, a3] + [b0, b1, b2, b3] -> [a0, b0, a1, b1]
    #[inline]
    pub fn unpacklo(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_unpacklo_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [self.inner[0], rhs.inner[0], self.inner[1], rhs.inner[1]],
            }
        }
    }

    /// 交错高位元素：[a0, a1, a2, a3] + [b0, b1, b2, b3] -> [a2, b2, a3, b3]
    #[inline]
    pub fn unpackhi(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_unpackhi_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [self.inner[2], rhs.inner[2], self.inner[3], rhs.inner[3]],
            }
        }
    }

    /// 移动低位到低位：[a0, a1, a2, a3] + [b0, b1, b2, b3] -> [a0, a1, b0, b1]
    #[inline]
    pub fn movelh(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_movelh_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [self.inner[0], self.inner[1], rhs.inner[0], rhs.inner[1]],
            }
        }
    }

    /// 移动高位到低位：[a0, a1, a2, a3] + [b0, b1, b2, b3] -> [b2, b3, a2, a3]
    #[inline]
    pub fn movehl(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_movehl_ps(self.inner, rhs.inner),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [rhs.inner[2], rhs.inner[3], self.inner[2], self.inner[3]],
            }
        }
    }
}
