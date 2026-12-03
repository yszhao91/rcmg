//! 四路无符号整数向量。
#[cfg(target_arch = "x86")]
use core::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

/// 4 个 u32 的 SIMD 向量（128-bit）
///
/// # 用途
/// - 哈希值
/// - 位操作
/// - 无符号整数运算
#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct U32x4 {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    inner: __m128i,
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    inner: [u32; 4],
}

impl U32x4 {
    /// 创建新的 u32 SIMD 向量
    #[inline]
    pub fn new(x: u32, y: u32, z: u32, w: u32) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_set_epi32(w as i32, z as i32, y as i32, x as i32),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self {
                inner: [x, y, z, w],
            }
        }
    }

    /// 创建所有元素相同的向量
    #[inline]
    pub fn splat(value: u32) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_set1_epi32(value as i32),
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            Self { inner: [value; 4] }
        }
    }

    /// 提取第 i 个元素
    #[inline]
    pub fn extract(self, index: usize) -> u32 {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            match index {
                0 => _mm_cvtsi128_si32(self.inner) as u32,
                1 => _mm_cvtsi128_si32(_mm_shuffle_epi32(self.inner, 0b01_01_01_01)) as u32,
                2 => _mm_cvtsi128_si32(_mm_shuffle_epi32(self.inner, 0b10_10_10_10)) as u32,
                3 => _mm_cvtsi128_si32(_mm_shuffle_epi32(self.inner, 0b11_11_11_11)) as u32,
                _ => _mm_cvtsi128_si32(_mm_shuffle_epi32(self.inner, 0b11_11_11_11)) as u32,
            }
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner[index]
        }
    }

    /// 转换为数组
    #[inline]
    pub fn to_array(self) -> [u32; 4] {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            let mut result = [0u32; 4];
            _mm_storeu_si128(result.as_mut_ptr() as *mut __m128i, self.inner);
            result
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner
        }
    }

    /// 水平加法：所有元素相加
    #[inline]
    pub fn horizontal_sum(self) -> u32 {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            let shuf = _mm_shuffle_epi32(self.inner, 0b01_00_11_10);
            let sum1 = _mm_add_epi32(self.inner, shuf);
            let shuf2 = _mm_shuffle_epi32(sum1, 0b00_00_00_01);
            let sum2 = _mm_add_epi32(sum1, shuf2);
            _mm_cvtsi128_si32(sum2) as u32
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.inner[0] + self.inner[1] + self.inner[2] + self.inner[3]
        }
    }

    /// 从原始 __m128i 创建（仅 x86/x86_64）
    ///
    /// # Safety
    ///
    /// 调用者必须确保 `inner` 是有效的 __m128i 值。
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[inline]
    pub unsafe fn from_raw(inner: __m128i) -> Self {
        Self { inner }
    }

    /// 获取原始 __m128i（仅 x86/x86_64）
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    #[inline]
    pub fn as_raw(self) -> __m128i {
        self.inner
    }
}

impl core::ops::Add for U32x4 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_add_epi32(self.inner, rhs.inner),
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

impl core::ops::Sub for U32x4 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_sub_epi32(self.inner, rhs.inner),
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

impl core::ops::Mul for U32x4 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        unsafe {
            Self {
                inner: _mm_mullo_epi32(self.inner, rhs.inner),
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
