//! `f32` 四元数的 SIMD 专用实现。

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
use core::ops::{Add, Mul, Sub};

use super::Quat;

// f32 专用 SIMD 优化
impl Quat<f32> {
    /// SIMD 优化的四元数乘法
    #[inline]
    pub fn mul_simd(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            use rcmg_simd::F32x4;

            // 四元数乘法公式：
            // x = w1*x2 + x1*w2 + y1*z2 - z1*y2
            // y = w1*y2 - x1*z2 + y1*w2 + z1*x2
            // z = w1*z2 + x1*y2 - y1*x2 + z1*w2
            // w = w1*w2 - x1*x2 - y1*y2 - z1*z2

            let w1 = F32x4::splat(self.w);
            let x1 = F32x4::splat(self.x);
            let y1 = F32x4::splat(self.y);
            let z1 = F32x4::splat(self.z);

            // 计算 x 分量
            let x = w1
                .mul(F32x4::splat(rhs.x))
                .add(x1.mul(F32x4::splat(rhs.w)))
                .add(y1.mul(F32x4::splat(rhs.z)))
                .sub(z1.mul(F32x4::splat(rhs.y)));

            // 计算 y 分量
            let y = w1
                .mul(F32x4::splat(rhs.y))
                .sub(x1.mul(F32x4::splat(rhs.z)))
                .add(y1.mul(F32x4::splat(rhs.w)))
                .add(z1.mul(F32x4::splat(rhs.x)));

            // 计算 z 分量
            let z = w1
                .mul(F32x4::splat(rhs.z))
                .add(x1.mul(F32x4::splat(rhs.y)))
                .sub(y1.mul(F32x4::splat(rhs.x)))
                .add(z1.mul(F32x4::splat(rhs.w)));

            // 计算 w 分量
            let w = w1
                .mul(F32x4::splat(rhs.w))
                .sub(x1.mul(F32x4::splat(rhs.x)))
                .sub(y1.mul(F32x4::splat(rhs.y)))
                .sub(z1.mul(F32x4::splat(rhs.z)));

            Self::from_xyzw(x.extract(0), y.extract(0), z.extract(0), w.extract(0))
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self * rhs
        }
    }

    /// 球面插值的兼容入口，复用原泛型内核与统一标量后端。
    ///
    /// 输入须为有限单位四元数，t在[0, 1]内表示两端之间的最短旋转路径。
    /// 保留原公开名称；当前不承诺此入口具有独立SIMD加速。
    #[inline]
    pub fn slerp_simd(self, end: Self, t: f32) -> Self {
        self.slerp(end, t)
    }

    /// 快速归一化（使用 rsqrt 近似）
    #[inline]
    pub fn normalize_fast(self) -> Self {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        {
            use rcmg_simd::F32x4;

            let v = F32x4::new(self.x, self.y, self.z, self.w);
            let len_sq = v.dot(v);

            // 使用 rsqrt 快速近似（比 sqrt + div 快 3-4 倍）
            let inv_len = F32x4::splat(len_sq).rsqrt().extract(0);

            // Newton-Raphson 迭代提高精度（可选）
            // inv_len = inv_len * (1.5 - 0.5 * len_sq * inv_len * inv_len);

            Self::from_xyzw(
                self.x * inv_len,
                self.y * inv_len,
                self.z * inv_len,
                self.w * inv_len,
            )
        }
        #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
        {
            self.normalize()
        }
    }
}
