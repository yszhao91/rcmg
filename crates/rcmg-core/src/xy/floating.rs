//! 原二维浮点正文；数值准入直接复用Core私有固定维核。
use super::XY;
use crate::{FloatScalar, SignedScalar};
use core::ops::Neg;

// 浮点数专用方法
impl<T: FloatScalar> XY<T> {
    /// 2D 叉积（返回标量，表示 z 分量）
    ///
    /// cross(a, b) = aₓbᵧ - aᵧbₓ
    #[inline]
    pub fn cross(self, other: Self) -> T {
        self.x * other.y - self.y * other.x
    }

    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.length_squared().sqrt()
    }

    /// 按原平方范数直接归一化；调用方保证非零有限且中间量可表示。
    /// 其它输入按IEEE传播；检查创建使用try_normalize。
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        Self {
            x: self.x / len,
            y: self.y / len,
        }
    }

    /// 检查归一化：零或非有限返回None，非零不使用固定长度阈值。
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let [x, y] = crate::reduction::unit_array([self.x, self.y])?;
        Some(Self::new(x, y))
    }

    /// 归一化，如果长度为 0 则返回零向量
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        self.try_normalize().unwrap_or(Self::ZERO)
    }

    /// 垂直坐标（逆时针旋转 90 度）
    ///
    /// perp(x, y) = (-y, x)
    #[inline]
    pub fn perp(self) -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self::new(SignedScalar::neg(self.y), self.x)
    }

    /// 线性插值
    ///
    /// lerp(a, b, t) = (1-t)a + tb
    #[inline(always)]
    pub fn lerp(self, other: Self, t: T) -> Self {
        self + (other - self) * t
    }

    /// 距离的平方
    #[inline]
    pub fn distance_squared(self, other: Self) -> T {
        (other - self).length_squared()
    }

    /// 距离
    #[inline]
    pub fn distance(self, other: Self) -> T {
        (other - self).length()
    }
}
