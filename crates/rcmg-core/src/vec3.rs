//! 三维向量（语义类型）

use crate::XYZ;
use crate::scalar::{FloatScalar, Scalar, SignedScalar};
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// 三维向量（表示位移、方向、速度等）
///
/// # 语义
///
/// `Vec3<T>` 表示三维空间中的**向量**（位移、方向、速度等），与 `Point3<T>`（位置）语义不同。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - OCCT: `gp_Vec`
/// - CGAL: `Vector_3<K>`
///
/// # 运算符语义
///
/// - `Vec3 + Vec3 → Vec3` - 向量加法
/// - `Vec3 - Vec3 → Vec3` - 向量减法
/// - `Vec3 * Scalar → Vec3` - 向量缩放
/// - `Vec3 / Scalar → Vec3` - 向量缩放
/// - `Vec3.dot(Vec3) → Scalar` - 点积
/// - `Vec3.cross(Vec3) → Vec3` - 叉积
///
/// # 与 Point3 的区别
///
/// - `Point3 + Point3` - ❌ 编译错误（两个位置相加无意义）
/// - `Point3 - Point3 → Vec3` - ✅ 两点相减得位移
/// - `Point3 + Vec3 → Point3` - ✅ 点沿向量平移
/// - `Vec3 + Vec3 → Vec3` - ✅ 向量加法
///
/// # 内存布局
///
/// ```text
/// [x: T, y: T, z: T]  // 12 字节（f32）或 24 字节（f64）
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_core::Vec3;
///
/// let v1 = Vec3::new(1.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
///
/// // 向量加法
/// let v3 = v1 + v2;
/// assert_eq!(v3, Vec3::new(1.0, 1.0, 0.0));
///
/// // 向量缩放
/// let v4 = v1 * 2.0;
/// assert_eq!(v4, Vec3::new(2.0, 0.0, 0.0));
///
/// // 点积
/// let dot = v1.dot(v2);
/// assert_eq!(dot, 0.0);
///
/// // 叉积
/// let cross = v1.cross(v2);
/// assert_eq!(cross, Vec3::new(0.0, 0.0, 1.0));
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Vec3<T = f32> {
    pub(crate) inner: XYZ<T>,
}

impl<T: Scalar> Vec3<T> {
    /// 零向量常量
    pub const ZERO: Self = Self { inner: XYZ::ZERO };

    /// 单位向量常量（所有分量为 1）
    pub const ONE: Self = Self { inner: XYZ::ONE };

    /// X 轴单位向量
    pub const X: Self = Self { inner: XYZ::X };

    /// Y 轴单位向量
    pub const Y: Self = Self { inner: XYZ::Y };

    /// Z 轴单位向量
    pub const Z: Self = Self { inner: XYZ::Z };

    /// 创建新向量
    #[inline]
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self {
            inner: XYZ::new(x, y, z),
        }
    }

    /// 创建所有分量相同的向量
    #[inline]
    pub fn splat(v: T) -> Self {
        Self {
            inner: XYZ::splat(v),
        }
    }

    /// 从 XYZ 创建向量
    #[inline]
    pub const fn from_xyz(xyz: XYZ<T>) -> Self {
        Self { inner: xyz }
    }

    /// 获取 X 分量
    #[inline]
    pub const fn x(&self) -> T {
        self.inner.x
    }

    /// 获取 Y 分量
    #[inline]
    pub const fn y(&self) -> T {
        self.inner.y
    }

    /// 获取 Z 分量
    #[inline]
    pub const fn z(&self) -> T {
        self.inner.z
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

    /// 设置 Z 分量
    #[inline]
    pub fn set_z(&mut self, z: T) {
        self.inner.z = z;
    }

    /// 负 X 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_x() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self {
            inner: XYZ::neg_x(),
        }
    }

    /// 负 Y 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_y() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self {
            inner: XYZ::neg_y(),
        }
    }

    /// 负 Z 轴单位向量（需要有符号类型）
    #[inline]
    pub fn neg_z() -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self {
            inner: XYZ::neg_z(),
        }
    }

    /// 点积
    ///
    /// dot(a, b) = aₓbₓ + aᵧbᵧ + aᵤbᵤ
    #[inline]
    pub fn dot(self, other: Self) -> T {
        self.inner.dot(other.inner)
    }

    /// 长度的平方
    #[inline]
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
        self.inner.max_element()
    }

    /// 最小分量值
    #[inline]
    pub fn min_element(self) -> T {
        self.inner.min_element()
    }
}

// 浮点数专用方法
impl<T: FloatScalar> Vec3<T> {
    /// 叉积
    ///
    /// cross(a, b) = (aᵧbᵤ - aᵤbᵧ, aᵤbₓ - aₓbᵤ, aₓbᵧ - aᵧbₓ)
    #[inline]
    pub fn cross(self, other: Self) -> Self {
        Self {
            inner: self.inner.cross(other.inner),
        }
    }

    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.inner.length()
    }

    /// 归一化（返回单位向量）
    ///
    /// 未检查运算；零/非有限/极端尺度可能产生非有限值，需拒绝时使用try_normalize。
    #[inline]
    pub fn normalize(self) -> Self {
        Self {
            inner: self.inner.normalize(),
        }
    }

    /// 检查归一化（零或非有限向量返回 None，有限非零按缩放核处理）
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        self.inner.try_normalize().map(|inner| Self { inner })
    }

    /// 归一化；零或非有限输入显式回退为零向量
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        Self {
            inner: self.inner.normalize_or_zero(),
        }
    }

    /// 线性插值
    ///
    /// lerp(a, b, t) = (1-t)a + tb
    #[inline]
    pub fn lerp(self, other: Self, t: T) -> Self {
        Self {
            inner: self.inner.lerp(other.inner, t),
        }
    }

    /// 距离的平方
    #[inline]
    pub fn distance_squared(self, other: Self) -> T {
        self.inner.distance_squared(other.inner)
    }

    /// 距离
    #[inline]
    pub fn distance(self, other: Self) -> T {
        self.inner.distance(other.inner)
    }

    /// 判断是否接近零向量
    #[inline]
    pub fn is_near_zero(self, epsilon: T) -> bool {
        self.length_squared() < epsilon * epsilon
    }

    /// 判断是否为单位向量
    #[inline]
    pub fn is_normalized(self, epsilon: T) -> bool {
        let len_sq = self.length_squared();
        (len_sq - T::ONE).abs() < epsilon
    }
}

// 运算符重载：Vec3 + Vec3 → Vec3
impl<T: Scalar> Add for Vec3<T> {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self {
            inner: self.inner + other.inner,
        }
    }
}

impl<T: Scalar> AddAssign for Vec3<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.inner += other.inner;
    }
}

// 运算符重载：Vec3 - Vec3 → Vec3
impl<T: Scalar> Sub for Vec3<T> {
    type Output = Self;

    #[inline]
    fn sub(self, other: Self) -> Self {
        Self {
            inner: self.inner - other.inner,
        }
    }
}

impl<T: Scalar> SubAssign for Vec3<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.inner -= other.inner;
    }
}

// 运算符重载：Vec3 * Scalar → Vec3
impl<T: Scalar> Mul<T> for Vec3<T> {
    type Output = Self;

    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self {
            inner: self.inner * scalar,
        }
    }
}

impl<T: Scalar> MulAssign<T> for Vec3<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.inner *= scalar;
    }
}

// 运算符重载：Vec3 / Scalar → Vec3
impl<T: Scalar> Div<T> for Vec3<T> {
    type Output = Self;

    #[inline]
    fn div(self, scalar: T) -> Self {
        Self {
            inner: self.inner / scalar,
        }
    }
}

impl<T: Scalar> DivAssign<T> for Vec3<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.inner /= scalar;
    }
}

// 运算符重载：-Vec3 → Vec3
impl<T: SignedScalar + Neg<Output = T>> Neg for Vec3<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.inner.x, -self.inner.y, -self.inner.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec3_creation() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(v.x(), 1.0);
        assert_eq!(v.y(), 2.0);
        assert_eq!(v.z(), 3.0);
    }

    #[test]
    fn test_vec3_constants() {
        assert_eq!(Vec3::<f32>::ZERO, Vec3::new(0.0, 0.0, 0.0));
        assert_eq!(Vec3::<f32>::ONE, Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(Vec3::<f32>::X, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(Vec3::<f32>::Y, Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(Vec3::<f32>::Z, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_vec3_addition() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(4.0, 5.0, 6.0);
        let v3 = v1 + v2;
        assert_eq!(v3, Vec3::new(5.0, 7.0, 9.0));
    }

    #[test]
    fn test_vec3_subtraction() {
        let v1 = Vec3::new(4.0, 5.0, 6.0);
        let v2 = Vec3::new(1.0, 2.0, 3.0);
        let v3 = v1 - v2;
        assert_eq!(v3, Vec3::new(3.0, 3.0, 3.0));
    }

    #[test]
    fn test_vec3_scalar_multiplication() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = v1 * 2.0;
        assert_eq!(v2, Vec3::new(2.0, 4.0, 6.0));
    }

    #[test]
    fn test_vec3_scalar_division() {
        let v1 = Vec3::new(2.0, 4.0, 6.0);
        let v2 = v1 / 2.0;
        assert_eq!(v2, Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_vec3_dot_product() {
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);
        assert_eq!(v1.dot(v2), 0.0);

        let v3 = Vec3::new(1.0, 2.0, 3.0);
        let v4 = Vec3::new(4.0, 5.0, 6.0);
        assert_eq!(v3.dot(v4), 32.0);
    }

    #[test]
    fn test_vec3_cross_product() {
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);
        let v3 = v1.cross(v2);
        assert_eq!(v3, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_vec3_length() {
        let v = Vec3::new(3.0, 4.0, 0.0);
        assert_eq!(v.length(), 5.0);
        assert_eq!(v.length_squared(), 25.0);
    }

    #[test]
    fn test_vec3_normalize() {
        let v = Vec3::new(3.0, 4.0, 0.0);
        let normalized = v.normalize();
        assert!((normalized.length() - 1.0).abs() < 1e-6);
        assert_eq!(normalized, Vec3::new(0.6, 0.8, 0.0));
    }

    #[test]
    fn test_vec3_negation() {
        let v = Vec3::new(1.0, -2.0, 3.0);
        let neg_v = -v;
        assert_eq!(neg_v, Vec3::new(-1.0, 2.0, -3.0));
    }

    #[test]
    fn test_vec3_is_normalized() {
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        assert!(v1.is_normalized(1e-6));

        let v2 = Vec3::new(3.0, 4.0, 0.0);
        assert!(!v2.is_normalized(1e-6));

        let v3 = v2.normalize();
        assert!(v3.is_normalized(1e-6));
    }

    // === 边界条件测试 ===

    #[test]
    fn test_vec3_zero_vector() {
        let v = Vec3::<f32>::ZERO;
        assert_eq!(v.length_squared(), 0.0);
        assert_eq!(v.length(), 0.0);
        assert_eq!(v.dot(Vec3::new(1.0, 2.0, 3.0)), 0.0);
    }

    #[test]
    fn test_vec3_normalize_zero() {
        let v = Vec3::<f32>::ZERO;
        let normalized = v.normalize();
        assert!(normalized.x().is_nan() || normalized.x() == 0.0);
    }

    #[test]
    fn test_vec3_very_small_vector() {
        let v = Vec3::new(1e-20_f32, 1e-20_f32, 1e-20_f32);
        let len = v.length();
        assert!(len > 0.0);
        assert!(len < 1e-19);
    }

    #[test]
    fn test_vec3_very_large_vector() {
        let v = Vec3::new(1e10_f32, 1e10_f32, 1e10_f32);
        let len = v.length();
        assert!(len > 1e10);
        assert!(len.is_finite());
    }

    #[test]
    fn test_vec3_cross_parallel() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(2.0, 4.0, 6.0);
        let cross = v1.cross(v2);
        assert!(cross.length() < 1e-6);
    }

    #[test]
    fn test_vec3_cross_antiparallel() {
        let v1 = Vec3::new(1.0, 2.0, 3.0);
        let v2 = Vec3::new(-1.0, -2.0, -3.0);
        let cross = v1.cross(v2);
        assert!(cross.length() < 1e-6);
    }

    #[test]
    fn test_vec3_dot_orthogonal() {
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);
        assert_eq!(v1.dot(v2), 0.0);
    }

    #[test]
    fn test_vec3_scalar_multiply_zero() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let result = v * 0.0;
        assert_eq!(result, Vec3::ZERO);
    }

    #[test]
    fn test_vec3_scalar_multiply_negative() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let result = v * -2.0;
        assert_eq!(result, Vec3::new(-2.0, -4.0, -6.0));
    }

    #[test]
    fn test_vec3_division_by_one() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let result = v / 1.0;
        assert_eq!(result, v);
    }

    #[test]
    fn test_vec3_add_zero() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let result = v + Vec3::ZERO;
        assert_eq!(result, v);
    }

    #[test]
    fn test_vec3_subtract_self() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let result = v - v;
        assert_eq!(result, Vec3::ZERO);
    }

    #[test]
    fn test_vec3_length_unit_vectors() {
        assert_eq!(Vec3::<f32>::X.length(), 1.0);
        assert_eq!(Vec3::<f32>::Y.length(), 1.0);
        assert_eq!(Vec3::<f32>::Z.length(), 1.0);
    }

    #[test]
    fn test_vec3_cross_basis_vectors() {
        let x = Vec3::<f32>::X;
        let y = Vec3::<f32>::Y;
        let z = Vec3::<f32>::Z;

        assert_eq!(x.cross(y), z);
        assert_eq!(y.cross(z), x);
        assert_eq!(z.cross(x), y);
    }

    #[test]
    fn test_vec3_double_negation() {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let result = -(-v);
        assert_eq!(result, v);
    }
}
