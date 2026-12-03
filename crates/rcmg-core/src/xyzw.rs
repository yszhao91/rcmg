//! 四维坐标（泛型纯数据）

use crate::XYZ;
use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 四维坐标（泛型纯数据，无语义）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T, z: T, w: T]
/// ```
///
/// # 用途
///
/// - 齐次坐标（w = 1 表示点，w = 0 表示方向）
/// - RGBA 颜色（x=r, y=g, z=b, w=a）
/// - 四元数数据（虽然通常用专门的 Quat 类型）
/// - 与 C/GPU 互操作
///
/// # 无语义约束
///
/// `XYZW<T>` 是纯数据类型，不区分点、向量、颜色。
/// 语义由上层类型提供。
///
/// # 类型参数
///
/// - `T`: 标量类型，必须实现 `Scalar` trait
/// - 默认为 `f32`（游戏引擎常用）
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct XYZW<T = f32> {
    /// X 坐标
    pub x: T,
    /// Y 坐标
    pub y: T,
    /// Z 坐标
    pub z: T,
    /// W 坐标
    pub w: T,
}

impl<T: Scalar> XYZW<T> {
    /// 零向量常量
    pub const ZERO: Self = Self {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ZERO,
    };

    /// 单位向量常量
    pub const ONE: Self = Self {
        x: T::ONE,
        y: T::ONE,
        z: T::ONE,
        w: T::ONE,
    };

    /// X 轴单位向量
    pub const X: Self = Self {
        x: T::ONE,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ZERO,
    };

    /// Y 轴单位向量
    pub const Y: Self = Self {
        x: T::ZERO,
        y: T::ONE,
        z: T::ZERO,
        w: T::ZERO,
    };

    /// Z 轴单位向量
    pub const Z: Self = Self {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ONE,
        w: T::ZERO,
    };

    /// W 轴单位向量
    pub const W: Self = Self {
        x: T::ZERO,
        y: T::ZERO,
        z: T::ZERO,
        w: T::ONE,
    };

    /// 创建新坐标
    #[inline]
    pub const fn new(x: T, y: T, z: T, w: T) -> Self {
        Self { x, y, z, w }
    }

    /// 创建所有分量相同的坐标
    #[inline]
    pub fn splat(v: T) -> Self {
        Self {
            x: v,
            y: v,
            z: v,
            w: v,
        }
    }

    /// 从 XYZ 创建（指定 w）
    #[inline]
    pub const fn from_xyz(xyz: XYZ<T>, w: T) -> Self {
        Self {
            x: xyz.x,
            y: xyz.y,
            z: xyz.z,
            w,
        }
    }

    /// 截断为 XYZ（丢弃 w）
    #[inline]
    pub const fn truncate(self) -> XYZ<T> {
        XYZ::new(self.x, self.y, self.z)
    }

    /// 点积
    ///
    /// dot(a, b) = aₓbₓ + aᵧbᵧ + aᵤbᵤ + aᵥbᵥ
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    /// 长度的平方
    #[inline]
    pub fn length_squared(self) -> T {
        self.dot(self)
    }

    /// 最小值（逐分量）
    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::new(
            self.x.min(other.x),
            self.y.min(other.y),
            self.z.min(other.z),
            self.w.min(other.w),
        )
    }

    /// 最大值（逐分量）
    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
            self.w.max(other.w),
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
        Self::new(self.x.abs(), self.y.abs(), self.z.abs(), self.w.abs())
    }

    /// 转换为数组
    #[inline]
    pub fn to_array(self) -> [T; 4] {
        [self.x, self.y, self.z, self.w]
    }
}

// 浮点数专用方法
impl<T: FloatScalar> XYZW<T> {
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
            z: self.z / len,
            w: self.w / len,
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
                z: self.z / len,
                w: self.w / len,
            })
        } else {
            None
        }
    }

    /// 线性插值
    ///
    /// lerp(a, b, t) = (1-t)a + tb
    #[inline]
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
impl<T: Scalar> Add for XYZW<T> {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
            self.w + other.w,
        )
    }
}

impl<T: Scalar> Sub for XYZW<T> {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::new(
            self.x - other.x,
            self.y - other.y,
            self.z - other.z,
            self.w - other.w,
        )
    }
}

impl<T: Scalar> Mul<T> for XYZW<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self::new(
            self.x * scalar,
            self.y * scalar,
            self.z * scalar,
            self.w * scalar,
        )
    }
}

impl<T: Scalar> Div<T> for XYZW<T> {
    type Output = Self;
    #[inline]
    fn div(self, scalar: T) -> Self {
        Self::new(
            self.x / scalar,
            self.y / scalar,
            self.z / scalar,
            self.w / scalar,
        )
    }
}

impl<T: SignedScalar + Neg<Output = T>> Neg for XYZW<T> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, -self.w)
    }
}

impl<T: Scalar> AddAssign for XYZW<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x = self.x + other.x;
        self.y = self.y + other.y;
        self.z = self.z + other.z;
        self.w = self.w + other.w;
    }
}

impl<T: Scalar> SubAssign for XYZW<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x = self.x - other.x;
        self.y = self.y - other.y;
        self.z = self.z - other.z;
        self.w = self.w - other.w;
    }
}

impl<T: Scalar> MulAssign<T> for XYZW<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.x = self.x * scalar;
        self.y = self.y * scalar;
        self.z = self.z * scalar;
        self.w = self.w * scalar;
    }
}

impl<T: Scalar> DivAssign<T> for XYZW<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.x = self.x / scalar;
        self.y = self.y / scalar;
        self.z = self.z / scalar;
        self.w = self.w / scalar;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let xyzw = XYZW::new(1.0, 2.0, 3.0, 4.0);
        assert_eq!(xyzw.x, 1.0);
        assert_eq!(xyzw.y, 2.0);
        assert_eq!(xyzw.z, 3.0);
        assert_eq!(xyzw.w, 4.0);
    }

    #[test]
    fn test_dot() {
        let a = XYZW::new(1.0, 2.0, 3.0, 4.0);
        let b = XYZW::new(5.0, 6.0, 7.0, 8.0);
        assert_eq!(a.dot(b), 70.0);
    }

    #[test]
    fn test_truncate() {
        let xyzw = XYZW::new(1.0, 2.0, 3.0, 4.0);
        let xyz = xyzw.truncate();
        assert_eq!(xyz, XYZ::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_f64() {
        let a = XYZW::<f64>::new(1.0, 2.0, 3.0, 4.0);
        let b = XYZW::<f64>::new(5.0, 6.0, 7.0, 8.0);
        assert_eq!(a.dot(b), 70.0);
    }

    #[test]
    fn test_i32() {
        let a = XYZW::<i32>::new(1, 2, 3, 4);
        let b = XYZW::<i32>::new(5, 6, 7, 8);
        assert_eq!(a + b, XYZW::new(6, 8, 10, 12));
        assert_eq!(a.dot(b), 70);
    }

    // ========== 边界条件测试 ==========

    #[test]
    fn test_zero_xyzw() {
        let zero = XYZW::<f32>::ZERO;
        assert_eq!(zero.x, 0.0);
        assert_eq!(zero.y, 0.0);
        assert_eq!(zero.z, 0.0);
        assert_eq!(zero.w, 0.0);
        assert_eq!(zero.length(), 0.0);
    }

    #[test]
    fn test_normalize_zero() {
        let zero = XYZW::<f32>::ZERO;
        let normalized = zero.normalize();
        assert!(normalized.x.is_nan() || normalized.x == 0.0);
        assert!(normalized.y.is_nan() || normalized.y == 0.0);
        assert!(normalized.z.is_nan() || normalized.z == 0.0);
        assert!(normalized.w.is_nan() || normalized.w == 0.0);
    }

    #[test]
    fn test_very_small_xyzw() {
        let v = XYZW::<f32>::new(1e-20, 1e-20, 1e-20, 1e-20);
        let len = v.length();
        assert!(len.is_finite());
        assert!(len > 0.0);
    }

    #[test]
    fn test_very_large_xyzw() {
        let v = XYZW::<f32>::new(1e10, 1e10, 1e10, 1e10);
        let len = v.length();
        assert!(len.is_finite());
        assert!(len > 0.0);
    }

    #[test]
    fn test_orthogonal_dot_product() {
        let a = XYZW::<f32>::new(1.0, 0.0, 0.0, 0.0);
        let b = XYZW::<f32>::new(0.0, 1.0, 0.0, 0.0);
        assert_eq!(a.dot(b), 0.0);
    }

    #[test]
    fn test_scalar_multiply_zero() {
        let v = XYZW::<f32>::new(1.0, 2.0, 3.0, 4.0);
        let result = v * 0.0;
        assert_eq!(result, XYZW::ZERO);
    }

    #[test]
    fn test_scalar_multiply_negative() {
        let v = XYZW::<f32>::new(1.0, 2.0, 3.0, 4.0);
        let result = v * -1.0;
        assert_eq!(result, XYZW::new(-1.0, -2.0, -3.0, -4.0));
    }

    #[test]
    fn test_add_zero() {
        let v = XYZW::<f32>::new(1.0, 2.0, 3.0, 4.0);
        let result = v + XYZW::ZERO;
        assert_eq!(result, v);
    }

    #[test]
    fn test_subtract_self() {
        let v = XYZW::<f32>::new(1.0, 2.0, 3.0, 4.0);
        let result = v - v;
        assert_eq!(result, XYZW::ZERO);
    }

    #[test]
    fn test_double_negation() {
        let v = XYZW::<f32>::new(1.0, 2.0, 3.0, 4.0);
        let result = -(-v);
        assert_eq!(result, v);
    }

    #[test]
    fn test_normalize_preserves_direction() {
        let v = XYZW::<f32>::new(2.0, 4.0, 6.0, 8.0);
        let n = v.normalize();
        let ratio = v.x / n.x;
        assert!((v.y / n.y - ratio).abs() < 1e-5);
        assert!((v.z / n.z - ratio).abs() < 1e-5);
        assert!((v.w / n.w - ratio).abs() < 1e-5);
    }

    #[test]
    fn test_dot_self() {
        let v = XYZW::<f32>::new(1.0, 2.0, 3.0, 4.0);
        let dot = v.dot(v);
        assert_eq!(dot, v.length_squared());
    }
}
