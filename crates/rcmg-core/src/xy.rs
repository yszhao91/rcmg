//! 二维坐标（泛型纯数据）

use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 二维坐标（泛型纯数据，无语义）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T]
/// ```
///
/// # 用途
///
/// - 存储二维坐标数据
/// - 作为 Vec2/Point2/Dir2 的底层数据
/// - 与 C/GPU 互操作
///
/// # 无语义约束
///
/// `XY<T>` 是纯数据类型，不区分点、向量、方向。
/// 语义由上层类型提供（rcmg-game 的 Vec2，rcmg-geometry 的 Point2/Dir2）。
///
/// # 类型参数
///
/// - `T`: 标量类型，必须实现 `Scalar` trait
/// - 默认为 `f32`（游戏引擎常用）
///
/// # 示例
///
/// ```
/// use rcmg_core::XY;
///
/// // 默认 f32
/// let a = XY::new(1.0, 2.0);
/// let b = XY::new(3.0, 4.0);
/// let dot = a.dot(b);
///
/// // 显式 f64
/// let c = XY::<f64>::new(1.0, 2.0);
///
/// // 整数
/// let d = XY::<i32>::new(1, 2);
/// ```
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct XY<T = f32> {
    /// X 坐标
    pub x: T,
    /// Y 坐标
    pub y: T,
}

impl<T: Scalar> XY<T> {
    /// 零向量常量
    pub const ZERO: Self = Self {
        x: T::ZERO,
        y: T::ZERO,
    };

    /// 单位向量常量
    pub const ONE: Self = Self {
        x: T::ONE,
        y: T::ONE,
    };

    /// X 轴单位向量
    pub const X: Self = Self {
        x: T::ONE,
        y: T::ZERO,
    };

    /// Y 轴单位向量
    pub const Y: Self = Self {
        x: T::ZERO,
        y: T::ONE,
    };

    /// 创建新坐标
    #[inline(always)]
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    /// 创建所有分量相同的坐标
    #[inline]
    pub fn splat(v: T) -> Self {
        Self { x: v, y: v }
    }

    /// 点积
    ///
    /// dot(a, b) = aₓbₓ + aᵧbᵧ
    #[inline(always)]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y
    }

    /// 长度的平方
    #[inline(always)]
    pub fn length_squared(self) -> T {
        self.dot(self)
    }

    /// 最小值（逐分量）
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    /// 最大值（逐分量）
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    /// 限制在范围内（逐分量）
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }

    /// 绝对值（逐分量）
    #[inline]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }

    /// 转换为数组
    #[inline]
    pub fn to_array(self) -> [T; 2] {
        [self.x, self.y]
    }

    /// 逐分量相等比较
    #[inline]
    pub fn cmpeq(self, other: Self) -> XY<bool>
    where
        T: PartialEq,
    {
        XY {
            x: self.x == other.x,
            y: self.y == other.y,
        }
    }
}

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

    /// 归一化（返回单位坐标）
    ///
    /// # Panics
    ///
    /// 如果长度为 0，则 panic
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        Self {
            x: self.x / len,
            y: self.y / len,
        }
    }

    /// 安全归一化（如果长度为 0，返回 None）
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        let len_sq = self.length_squared();
        let epsilon = T::from_f32(1e-10);
        if len_sq > epsilon {
            let len = len_sq.sqrt();
            Some(Self {
                x: self.x / len,
                y: self.y / len,
            })
        } else {
            None
        }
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

// 算术运算符实现
impl<T: Scalar> Add for XY<T> {
    type Output = Self;
    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl<T: Scalar> Sub for XY<T> {
    type Output = Self;
    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl<T: Scalar> Mul<T> for XY<T> {
    type Output = Self;
    #[inline(always)]
    fn mul(self, scalar: T) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }
}

impl<T: Scalar> Div<T> for XY<T> {
    type Output = Self;
    #[inline]
    fn div(self, scalar: T) -> Self {
        Self::new(self.x / scalar, self.y / scalar)
    }
}

impl<T: SignedScalar + Neg<Output = T>> Neg for XY<T> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl<T: Scalar> AddAssign for XY<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x = self.x + other.x;
        self.y = self.y + other.y;
    }
}

impl<T: Scalar> SubAssign for XY<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x = self.x - other.x;
        self.y = self.y - other.y;
    }
}

impl<T: Scalar> MulAssign<T> for XY<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.x = self.x * scalar;
        self.y = self.y * scalar;
    }
}

impl<T: Scalar> DivAssign<T> for XY<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.x = self.x / scalar;
        self.y = self.y / scalar;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let xy = XY::new(1.0, 2.0);
        assert_eq!(xy.x, 1.0);
        assert_eq!(xy.y, 2.0);
    }

    #[test]
    fn test_add() {
        let a = XY::new(1.0, 2.0);
        let b = XY::new(3.0, 4.0);
        assert_eq!(a + b, XY::new(4.0, 6.0));
    }

    #[test]
    fn test_dot() {
        let a = XY::new(1.0, 0.0);
        let b = XY::new(0.0, 1.0);
        assert_eq!(a.dot(b), 0.0);

        let c = XY::new(1.0, 2.0);
        let d = XY::new(3.0, 4.0);
        assert_eq!(c.dot(d), 11.0);
    }

    #[test]
    fn test_cross() {
        let a = XY::new(1.0, 0.0);
        let b = XY::new(0.0, 1.0);
        assert_eq!(a.cross(b), 1.0);
    }

    #[test]
    fn test_length() {
        let xy = XY::new(3.0, 4.0);
        assert_eq!(xy.length(), 5.0);
    }

    #[test]
    fn test_normalize() {
        let xy = XY::new(3.0, 4.0);
        let n = xy.normalize();
        assert!((n.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_perp() {
        let xy = XY::new(1.0, 0.0);
        assert_eq!(xy.perp(), XY::new(0.0, 1.0));
    }

    #[test]
    fn test_f64() {
        let a = XY::<f64>::new(1.0, 2.0);
        let b = XY::<f64>::new(3.0, 4.0);
        assert_eq!(a.dot(b), 11.0);
    }

    #[test]
    fn test_i32() {
        let a = XY::<i32>::new(1, 2);
        let b = XY::<i32>::new(3, 4);
        assert_eq!(a + b, XY::new(4, 6));
        assert_eq!(a.dot(b), 11);
    }
}
