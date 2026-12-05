//! 二维向量（语义类型）

use crate::XY;
use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 二维向量（表示位移、方向、速度等）
///
/// # 语义
///
/// `Vec2<T>` 表示二维空间中的**向量**（位移、方向、速度等），与 `Point2<T>`（位置）语义不同。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - OCCT: `gp_Vec2d`
/// - CGAL: `Vector_2<K>`
///
/// # 运算符语义
///
/// - `Vec2 + Vec2 → Vec2` - 向量加法
/// - `Vec2 - Vec2 → Vec2` - 向量减法
/// - `Vec2 * Scalar → Vec2` - 向量缩放
/// - `Vec2 / Scalar → Vec2` - 向量缩放
/// - `Vec2.dot(Vec2) → Scalar` - 点积
/// - `Vec2.cross(Vec2) → Scalar` - 叉积（2D 返回标量）
///
/// # 与 Point2 的区别
///
/// - `Point2 + Point2` - ❌ 编译错误（两个位置相加无意义）
/// - `Point2 - Point2 → Vec2` - ✅ 两点相减得位移
/// - `Point2 + Vec2 → Point2` - ✅ 点沿向量平移
/// - `Vec2 + Vec2 → Vec2` - ✅ 向量加法
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T]  // 8 字节（f32）或 16 字节（f64）
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_core::Vec2;
///
/// let v1 = Vec2::new(1.0, 0.0);
/// let v2 = Vec2::new(0.0, 1.0);
///
/// // 向量加法
/// let v3 = v1 + v2;
/// assert_eq!(v3, Vec2::new(1.0, 1.0));
///
/// // 向量缩放
/// let v4 = v1 * 2.0;
/// assert_eq!(v4, Vec2::new(2.0, 0.0));
///
/// // 点积
/// let dot = v1.dot(v2);
/// assert_eq!(dot, 0.0);
///
/// // 叉积（2D 返回标量）
/// let cross = v1.cross(v2);
/// assert_eq!(cross, 1.0);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Vec2<T = f32> {
    pub(crate) inner: XY<T>,
}

impl<T: Scalar> Vec2<T> {
    /// 零向量常量
    pub const ZERO: Self = Self { inner: XY::ZERO };

    /// 单位向量常量（所有分量为 1）
    pub const ONE: Self = Self { inner: XY::ONE };

    /// X 轴单位向量
    pub const X: Self = Self { inner: XY::X };

    /// Y 轴单位向量
    pub const Y: Self = Self { inner: XY::Y };

    /// 创建新向量
    #[inline(always)]
    pub const fn new(x: T, y: T) -> Self {
        Self {
            inner: XY::new(x, y),
        }
    }

    /// 创建所有分量相同的向量
    #[inline]
    pub fn splat(v: T) -> Self {
        Self {
            inner: XY::splat(v),
        }
    }

    /// 从 XY 创建向量
    #[inline(always)]
    pub const fn from_xy(xy: XY<T>) -> Self {
        Self { inner: xy }
    }

    /// 获取 X 分量
    #[inline(always)]
    pub const fn x(&self) -> T {
        self.inner.x
    }

    /// 获取 Y 分量
    #[inline(always)]
    pub const fn y(&self) -> T {
        self.inner.y
    }

    /// 设置 X 分量
    #[inline]
    pub fn set_x(&mut self, x: T) {
        self.inner.x = x;
    }

    /// 设置 Y 分量
    #[inline]
    pub fn set_y(&mut self, y: T) {
        self.inner.y = y;
    }

    /// 负 X 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_x() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self::new(T::ZERO - T::ONE, T::ZERO)
    }

    /// 负 Y 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_y() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self::new(T::ZERO, T::ZERO - T::ONE)
    }

    /// 点积
    ///
    /// dot(a, b) = aₓbₓ + aᵧbᵧ
    #[inline(always)]
    pub fn dot(self, other: Self) -> T {
        self.inner.dot(other.inner)
    }

    /// 长度的平方
    #[inline(always)]
    pub fn length_squared(self) -> T {
        self.inner.length_squared()
    }

    /// 最小值（逐分量）
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self {
            inner: self.inner.min(other.inner),
        }
    }

    /// 最大值（逐分量）
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self {
            inner: self.inner.max(other.inner),
        }
    }

    /// 限制在范围内（逐分量）
    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self {
            inner: self.inner.clamp(min.inner, max.inner),
        }
    }

    /// 绝对值（逐分量）
    #[inline]
    pub fn abs(self) -> Self {
        Self {
            inner: self.inner.abs(),
        }
    }

    /// 最大分量值
    #[inline]
    pub fn max_element(self) -> T {
        self.inner.x.max(self.inner.y)
    }

    /// 最小分量值
    #[inline]
    pub fn min_element(self) -> T {
        self.inner.x.min(self.inner.y)
    }

    /// 扩展为三维向量
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::Vec2;
    ///
    /// let v2 = Vec2::new(1.0, 2.0);
    /// let v3 = v2.extend(3.0);
    /// // v3 是 Vec3::new(1.0, 2.0, 3.0)
    /// ```
    #[inline]
    pub fn extend(self, z: T) -> crate::Vec3<T> {
        crate::Vec3::new(self.inner.x, self.inner.y, z)
    }
}

mod floating;
mod ops;
#[cfg(test)]
mod tests;
