//! 标量常量、比较及既有扩维合同。
use super::XYZ;
use crate::scalar::{Scalar, SignedScalar};
use core::ops::Neg;
impl<T: Scalar> XYZ<T> {
    /// 零向量常量
    pub const ZERO: Self = Self {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
    };

    /// 单位向量常量
    pub const ONE: Self = Self {
        x: T::ONE,
        y: T::ONE,
        z: T::ONE,
    };

    /// X 轴单位向量
    pub const X: Self = Self {
        x: T::ONE,
        y: T::ZERO,
        z: T::ZERO,
    };

    /// Y 轴单位向量
    pub const Y: Self = Self {
        x: T::ZERO,
        y: T::ONE,
        z: T::ZERO,
    };

    /// Z 轴单位向量
    pub const Z: Self = Self {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ONE,
    };

    /// 负 X 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_x() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self::new(T::ZERO - T::ONE, T::ZERO, T::ZERO)
    }

    /// 负 Y 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_y() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self::new(T::ZERO, T::ZERO - T::ONE, T::ZERO)
    }

    /// 负 Z 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_z() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self::new(T::ZERO, T::ZERO, T::ZERO - T::ONE)
    }

    /// 最小值（逐分量）
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(
            self.x.min(other.x),
            self.y.min(other.y),
            self.z.min(other.z),
        )
    }

    /// 最大值（逐分量）
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
        )
    }

    /// 限制在范围内（逐分量）
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }

    /// 绝对值（逐分量）
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs())
    }

    /// 最大分量值
    #[inline]
    pub fn max_element(self) -> T {
        self.x.max(self.y).max(self.z)
    }

    /// 最小分量值
    #[inline]
    pub fn min_element(self) -> T {
        self.x.min(self.y).min(self.z)
    }

    /// 扩展为四维向量 XYZW
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::{XYZ, XYZW};
    ///
    /// let v3 = XYZ::new(1.0, 2.0, 3.0);
    /// let v4 = v3.extend(1.0);
    /// assert_eq!(v4, XYZW::new(1.0, 2.0, 3.0, 1.0));
    /// ```
    #[inline]
    pub fn extend(self, w: T) -> crate::XYZW<T> {
        crate::XYZW::new(self.x, self.y, self.z, w)
    }
}

// f32 特化的负向量常量
impl XYZ<f32> {
    /// 负 X 轴单位向量
    pub const NEG_X: Self = Self {
        x: -1.0,
        y: 0.0,
        z: 0.0,
    };

    /// 负 Y 轴单位向量
    pub const NEG_Y: Self = Self {
        x: 0.0,
        y: -1.0,
        z: 0.0,
    };

    /// 负 Z 轴单位向量
    pub const NEG_Z: Self = Self {
        x: 0.0,
        y: 0.0,
        z: -1.0,
    };
}
