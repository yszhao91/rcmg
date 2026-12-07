//! 基础向量代数同一实现支持普通浮点、整数和非Copy微分标量。
use super::XYZ;
use core::ops::{Add, Mul, Sub};

impl<T: Add<Output = T> + Mul<Output = T>> XYZ<T> {
    /// 点积；按原x、y、z顺序累加，各分量只消费一次。
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

impl<T: Clone + Add<Output = T> + Mul<Output = T>> XYZ<T> {
    /// 长度平方；克隆一次用于相同分量相乘，不要求隐式Copy。
    #[inline]
    pub fn length_squared(self) -> T {
        self.clone().dot(self)
    }
}

impl<T: Clone + Mul<Output = T> + Sub<Output = T>> XYZ<T> {
    /// 叉积；每个重复使用的原分量只克隆一次，保原浮点乘减顺序。
    #[inline]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y.clone() * other.z.clone() - self.z.clone() * other.y.clone(),
            self.z * other.x.clone() - self.x.clone() * other.z,
            self.x * other.y - self.y * other.x,
        )
    }
}
