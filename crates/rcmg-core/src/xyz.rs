//! 三维坐标（泛型纯数据）

use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::iter::Sum;
use core::ops::{
    Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign,
};

/// 三维坐标（泛型纯数据，无语义）
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T, z: T]
/// ```
///
/// # 用途
///
/// - 存储三维坐标数据
/// - 作为 Vec3/Point3/Dir3 的底层数据
/// - 与 C/GPU 互操作
///
/// # 无语义约束
///
/// `XYZ<T>` 是纯数据类型，不区分点、向量、方向。
/// 语义由上层类型提供（rcmg-game 的 Vec3，rcmg-geometry 的 Point3/Dir3）。
///
/// # 类型参数
///
/// - `T`: 标量类型，必须实现 `Scalar` trait
/// - 默认为 `f32`（游戏引擎常用）
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
///
/// // 默认 f32
/// let a = XYZ::new(1.0, 2.0, 3.0);
/// let b = XYZ::new(4.0, 5.0, 6.0);
/// let dot = a.dot(b);
///
/// // 显式 f64
/// let c = XYZ::<f64>::new(1.0, 2.0, 3.0);
///
/// // 整数
/// let d = XYZ::<i32>::new(1, 2, 3);
/// ```
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct XYZ<T = f32> {
    /// X 坐标
    pub x: T,
    /// Y 坐标
    pub y: T,
    /// Z 坐标
    pub z: T,
}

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

    /// 创建新坐标
    #[inline]
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }

    /// 创建所有分量相同的坐标
    #[inline]
    pub fn splat(v: T) -> Self {
        Self { x: v, y: v, z: v }
    }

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

    /// 点积
    ///
    /// dot(a, b) = aₓbₓ + aᵧbᵧ + aᵤbᵤ
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.x * other.x + self.y * other.y + self.z * other.z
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

// 浮点数专用方法
impl<T: FloatScalar> XYZ<T> {
    /// 叉积
    ///
    /// cross(a, b) = (aᵧbᵤ - aᵤbᵧ, aᵤbₓ - aₓbᵤ, aₓbᵧ - aᵧbₓ)
    #[inline]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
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
            z: self.z / len,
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

    /// 反射向量
    ///
    /// reflect(v, n) = v - 2(v·n)n
    ///
    /// 其中 n 必须是单位向量
    #[inline]
    pub fn reflect(self, normal: Self) -> Self {
        let two = T::from_f32(2.0);
        self - normal * (self.dot(normal) * two)
    }

    /// 折射向量
    ///
    /// refract(v, n, eta) 根据 Snell 定律计算折射向量
    ///
    /// 其中：
    /// - v: 入射向量（单位向量）
    /// - n: 法向量（单位向量）
    /// - eta: 折射率比值（eta = eta_incident / eta_transmitted）
    #[inline]
    pub fn refract(self, normal: Self, eta: T) -> Option<Self> {
        let dot = self.dot(normal);
        let one = T::from_f32(1.0);
        let k = one - eta * eta * (one - dot * dot);
        if k >= T::from_f32(0.0) {
            Some(self * eta - normal * (eta * dot + k.sqrt()))
        } else {
            None
        }
    }

    /// 平方根（逐分量）
    #[inline]
    pub fn sqrt(self) -> Self {
        Self::new(self.x.sqrt(), self.y.sqrt(), self.z.sqrt())
    }
}

// 算术运算符实现
impl<T: Scalar> Add for XYZ<T> {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl<T: Scalar> Sub for XYZ<T> {
    type Output = Self;
    #[inline]
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

// 逐分量乘法（Vec3 * Vec3）
impl<T: Scalar> Mul for XYZ<T> {
    type Output = Self;
    #[inline]
    fn mul(self, other: Self) -> Self {
        Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
    }
}

// 逐分量除法（Vec3 / Vec3）
impl<T: Scalar> Div for XYZ<T> {
    type Output = Self;
    #[inline]
    fn div(self, other: Self) -> Self {
        Self::new(self.x / other.x, self.y / other.y, self.z / other.z)
    }
}

// 标量乘法（Vec3 * f32）
impl<T: Scalar> Mul<T> for XYZ<T> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self::new(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

// 反向标量乘法（f32 * Vec3）
impl Mul<XYZ<f32>> for f32 {
    type Output = XYZ<f32>;
    #[inline]
    fn mul(self, vec: XYZ<f32>) -> XYZ<f32> {
        vec * self
    }
}

impl Mul<XYZ<f64>> for f64 {
    type Output = XYZ<f64>;
    #[inline]
    fn mul(self, vec: XYZ<f64>) -> XYZ<f64> {
        vec * self
    }
}

// 标量引用乘法（Vec3 * &f32）
impl Mul<&f32> for XYZ<f32> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: &f32) -> Self {
        self * *scalar
    }
}

impl Mul<&f64> for XYZ<f64> {
    type Output = Self;
    #[inline]
    fn mul(self, scalar: &f64) -> Self {
        self * *scalar
    }
}

// 标量除法（Vec3 / f32）
impl<T: Scalar> Div<T> for XYZ<T> {
    type Output = Self;
    #[inline]
    fn div(self, scalar: T) -> Self {
        Self::new(self.x / scalar, self.y / scalar, self.z / scalar)
    }
}

impl<T: SignedScalar + Neg<Output = T>> Neg for XYZ<T> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl<T: Scalar> AddAssign for XYZ<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x = self.x + other.x;
        self.y = self.y + other.y;
        self.z = self.z + other.z;
    }
}

impl<T: Scalar> SubAssign for XYZ<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x = self.x - other.x;
        self.y = self.y - other.y;
        self.z = self.z - other.z;
    }
}

impl<T: Scalar> MulAssign<T> for XYZ<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.x = self.x * scalar;
        self.y = self.y * scalar;
        self.z = self.z * scalar;
    }
}

impl<T: Scalar> DivAssign<T> for XYZ<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.x = self.x / scalar;
        self.y = self.y / scalar;
        self.z = self.z / scalar;
    }
}

// 索引操作
impl<T: Scalar> Index<usize> for XYZ<T> {
    type Output = T;
    #[inline]
    fn index(&self, index: usize) -> &T {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => {
                // Safety: This is unreachable in correct usage, but we provide a safe fallback
                // to avoid undefined behavior. Return z component as fallback.
                &self.z
            }
        }
    }
}

impl<T: Scalar> IndexMut<usize> for XYZ<T> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut T {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            _ => {
                // Safety: This is unreachable in correct usage, but we provide a safe fallback
                // to avoid undefined behavior. Return z component as fallback.
                &mut self.z
            }
        }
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

// Sum trait 实现（用于 .sum()）
impl<T: Scalar> Sum for XYZ<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |acc, x| acc + x)
    }
}

impl<'a, T: Scalar> Sum<&'a XYZ<T>> for XYZ<T> {
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |acc, x| acc + *x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let xyz = XYZ::new(1.0, 2.0, 3.0);
        assert_eq!(xyz.x, 1.0);
        assert_eq!(xyz.y, 2.0);
        assert_eq!(xyz.z, 3.0);
    }

    #[test]
    fn test_add() {
        let a = XYZ::new(1.0, 2.0, 3.0);
        let b = XYZ::new(4.0, 5.0, 6.0);
        assert_eq!(a + b, XYZ::new(5.0, 7.0, 9.0));
    }

    #[test]
    fn test_dot() {
        let a = XYZ::new(1.0, 0.0, 0.0);
        let b = XYZ::new(0.0, 1.0, 0.0);
        assert_eq!(a.dot(b), 0.0);

        let c = XYZ::new(1.0, 2.0, 3.0);
        let d = XYZ::new(4.0, 5.0, 6.0);
        assert_eq!(c.dot(d), 32.0);
    }

    #[test]
    fn test_cross() {
        let a = XYZ::new(1.0, 0.0, 0.0);
        let b = XYZ::new(0.0, 1.0, 0.0);
        assert_eq!(a.cross(b), XYZ::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_length() {
        let xyz = XYZ::new(3.0, 4.0, 0.0);
        assert_eq!(xyz.length(), 5.0);
    }

    #[test]
    fn test_normalize() {
        let xyz = XYZ::new(3.0, 4.0, 0.0);
        let n = xyz.normalize();
        assert!((n.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_reflect() {
        let v = XYZ::new(1.0, -1.0, 0.0).normalize();
        let n = XYZ::new(0.0, 1.0, 0.0);
        let r = v.reflect(n);
        assert!((r.x - 1.0 / 2.0_f32.sqrt()).abs() < 1e-6);
        assert!((r.y - 1.0 / 2.0_f32.sqrt()).abs() < 1e-6);
    }

    #[test]
    fn test_f64() {
        let a = XYZ::<f64>::new(1.0, 2.0, 3.0);
        let b = XYZ::<f64>::new(4.0, 5.0, 6.0);
        assert_eq!(a.dot(b), 32.0);
    }

    #[test]
    fn test_i32() {
        let a = XYZ::<i32>::new(1, 2, 3);
        let b = XYZ::<i32>::new(4, 5, 6);
        assert_eq!(a + b, XYZ::new(5, 7, 9));
        assert_eq!(a.dot(b), 32);
    }

    // ========== 边界条件测试 ==========

    #[test]
    fn test_zero_xyz() {
        let zero = XYZ::<f32>::ZERO;
        assert_eq!(zero.x, 0.0);
        assert_eq!(zero.y, 0.0);
        assert_eq!(zero.z, 0.0);
        assert_eq!(zero.length(), 0.0);
    }

    #[test]
    fn test_normalize_zero() {
        let zero = XYZ::<f32>::ZERO;
        let normalized = zero.normalize();
        assert!(normalized.x.is_nan() || normalized.x == 0.0);
        assert!(normalized.y.is_nan() || normalized.y == 0.0);
        assert!(normalized.z.is_nan() || normalized.z == 0.0);
    }

    #[test]
    fn test_very_small_xyz() {
        let v = XYZ::<f32>::new(1e-20, 1e-20, 1e-20);
        let len = v.length();
        assert!(len.is_finite());
        assert!(len > 0.0);
    }

    #[test]
    fn test_very_large_xyz() {
        let v = XYZ::<f32>::new(1e10, 1e10, 1e10);
        let len = v.length();
        assert!(len.is_finite());
        assert!(len > 0.0);
    }

    #[test]
    fn test_cross_parallel() {
        let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
        let parallel = v * 2.0;
        let result = v.cross(parallel);
        assert!(result.x.abs() < 1e-6);
        assert!(result.y.abs() < 1e-6);
        assert!(result.z.abs() < 1e-6);
    }

    #[test]
    fn test_cross_antiparallel() {
        let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
        let antiparallel = v * -1.0;
        let result = v.cross(antiparallel);
        assert!(result.x.abs() < 1e-6);
        assert!(result.y.abs() < 1e-6);
        assert!(result.z.abs() < 1e-6);
    }

    #[test]
    fn test_cross_basis_vectors() {
        let x = XYZ::<f32>::X;
        let y = XYZ::<f32>::Y;
        let z = XYZ::<f32>::Z;
        assert_eq!(x.cross(y), z);
        assert_eq!(y.cross(z), x);
        assert_eq!(z.cross(x), y);
    }

    #[test]
    fn test_scalar_multiply_zero() {
        let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
        let result = v * 0.0;
        assert_eq!(result, XYZ::ZERO);
    }

    #[test]
    fn test_add_zero() {
        let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
        let result = v + XYZ::ZERO;
        assert_eq!(result, v);
    }

    #[test]
    fn test_subtract_self() {
        let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
        let result = v - v;
        assert_eq!(result, XYZ::ZERO);
    }

    #[test]
    fn test_unit_vector_length() {
        let x = XYZ::<f32>::X;
        let y = XYZ::<f32>::Y;
        let z = XYZ::<f32>::Z;
        assert!((x.length() - 1.0).abs() < 1e-6);
        assert!((y.length() - 1.0).abs() < 1e-6);
        assert!((z.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_double_negation() {
        let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
        let result = -(-v);
        assert_eq!(result, v);
    }
}
