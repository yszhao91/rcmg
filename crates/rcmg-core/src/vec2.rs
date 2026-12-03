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
    #[inline]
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
    #[inline]
    pub const fn from_xy(xy: XY<T>) -> Self {
        Self { inner: xy }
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

// 浮点数专用方法
impl<T: FloatScalar> Vec2<T> {
    /// 叉积（2D 返回标量）
    ///
    /// cross(a, b) = aₓbᵧ - aᵧbₓ
    ///
    /// 返回值的符号表示旋转方向：
    /// - 正值：b 在 a 的逆时针方向
    /// - 负值：b 在 a 的顺时针方向
    /// - 零：a 和 b 平行
    #[inline]
    pub fn cross(self, other: Self) -> T {
        self.inner.cross(other.inner)
    }

    /// 长度
    #[inline]
    pub fn length(self) -> T {
        self.inner.length()
    }

    /// 归一化（返回单位向量）
    ///
    /// # Panics
    ///
    /// 如果长度为 0，则 panic
    #[inline]
    pub fn normalize(self) -> Self {
        Self {
            inner: self.inner.normalize(),
        }
    }

    /// 安全归一化（如果长度为 0，返回 None）
    #[inline]
    pub fn try_normalize(self) -> Option<Self> {
        self.inner.try_normalize().map(|inner| Self { inner })
    }

    /// 归一化，如果长度为 0 则返回零向量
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

    /// 旋转向量（逆时针）
    ///
    /// # 参数
    ///
    /// - `angle`: 旋转角度（弧度）
    #[inline]
    pub fn rotate(self, angle: T) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        Self::new(
            self.inner.x * cos - self.inner.y * sin,
            self.inner.x * sin + self.inner.y * cos,
        )
    }

    /// 垂直向量（逆时针旋转 90 度）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_core::Vec2;
    ///
    /// let v = Vec2::new(1.0, 0.0);
    /// let perp = v.perp();
    /// assert_eq!(perp, Vec2::new(0.0, 1.0));
    /// ```
    #[inline]
    pub fn perp(self) -> Self
    where
        T: SignedScalar + Neg<Output = T>,
    {
        Self {
            inner: self.inner.perp(),
        }
    }

    /// 计算与另一个向量的夹角（弧度）
    ///
    /// 返回值范围：[0, π]
    #[inline]
    pub fn angle(self, other: Self) -> T {
        let dot = self.dot(other);
        let len_product = self.length() * other.length();
        (dot / len_product).acos()
    }
}

// 运算符重载：Vec2 + Vec2 → Vec2
impl<T: Scalar> Add for Vec2<T> {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self {
            inner: self.inner + other.inner,
        }
    }
}

impl<T: Scalar> AddAssign for Vec2<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.inner += other.inner;
    }
}

// 运算符重载：Vec2 - Vec2 → Vec2
impl<T: Scalar> Sub for Vec2<T> {
    type Output = Self;

    #[inline]
    fn sub(self, other: Self) -> Self {
        Self {
            inner: self.inner - other.inner,
        }
    }
}

impl<T: Scalar> SubAssign for Vec2<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.inner -= other.inner;
    }
}

// 运算符重载：Vec2 * Scalar → Vec2
impl<T: Scalar> Mul<T> for Vec2<T> {
    type Output = Self;

    #[inline]
    fn mul(self, scalar: T) -> Self {
        Self {
            inner: self.inner * scalar,
        }
    }
}

impl<T: Scalar> MulAssign<T> for Vec2<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.inner *= scalar;
    }
}

// 运算符重载：Vec2 / Scalar → Vec2
impl<T: Scalar> Div<T> for Vec2<T> {
    type Output = Self;

    #[inline]
    fn div(self, scalar: T) -> Self {
        Self {
            inner: self.inner / scalar,
        }
    }
}

impl<T: Scalar> DivAssign<T> for Vec2<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.inner /= scalar;
    }
}

// 运算符重载：-Vec2 → Vec2
impl<T: SignedScalar + Neg<Output = T>> Neg for Vec2<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.inner.x, -self.inner.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec2_creation() {
        let v = Vec2::new(1.0, 2.0);
        assert_eq!(v.x(), 1.0);
        assert_eq!(v.y(), 2.0);
    }

    #[test]
    fn test_vec2_constants() {
        assert_eq!(Vec2::<f32>::ZERO, Vec2::new(0.0, 0.0));
        assert_eq!(Vec2::<f32>::ONE, Vec2::new(1.0, 1.0));
        assert_eq!(Vec2::<f32>::X, Vec2::new(1.0, 0.0));
        assert_eq!(Vec2::<f32>::Y, Vec2::new(0.0, 1.0));
    }

    #[test]
    fn test_vec2_addition() {
        let v1 = Vec2::new(1.0, 2.0);
        let v2 = Vec2::new(3.0, 4.0);
        let v3 = v1 + v2;
        assert_eq!(v3, Vec2::new(4.0, 6.0));
    }

    #[test]
    fn test_vec2_subtraction() {
        let v1 = Vec2::new(3.0, 4.0);
        let v2 = Vec2::new(1.0, 2.0);
        let v3 = v1 - v2;
        assert_eq!(v3, Vec2::new(2.0, 2.0));
    }

    #[test]
    fn test_vec2_scalar_multiplication() {
        let v1 = Vec2::new(1.0, 2.0);
        let v2 = v1 * 2.0;
        assert_eq!(v2, Vec2::new(2.0, 4.0));
    }

    #[test]
    fn test_vec2_scalar_division() {
        let v1 = Vec2::new(2.0, 4.0);
        let v2 = v1 / 2.0;
        assert_eq!(v2, Vec2::new(1.0, 2.0));
    }

    #[test]
    fn test_vec2_dot_product() {
        let v1 = Vec2::new(1.0, 0.0);
        let v2 = Vec2::new(0.0, 1.0);
        assert_eq!(v1.dot(v2), 0.0);

        let v3 = Vec2::new(1.0, 2.0);
        let v4 = Vec2::new(3.0, 4.0);
        assert_eq!(v3.dot(v4), 11.0);
    }

    #[test]
    fn test_vec2_cross_product() {
        let v1 = Vec2::new(1.0, 0.0);
        let v2 = Vec2::new(0.0, 1.0);
        let cross = v1.cross(v2);
        assert_eq!(cross, 1.0);
    }

    #[test]
    fn test_vec2_length() {
        let v = Vec2::new(3.0, 4.0);
        assert_eq!(v.length(), 5.0);
        assert_eq!(v.length_squared(), 25.0);
    }

    #[test]
    fn test_vec2_normalize() {
        let v = Vec2::new(3.0, 4.0);
        let normalized = v.normalize();
        assert!((normalized.length() - 1.0).abs() < 1e-6);
        assert_eq!(normalized, Vec2::new(0.6, 0.8));
    }

    #[test]
    fn test_vec2_negation() {
        let v = Vec2::new(1.0, -2.0);
        let neg_v = -v;
        assert_eq!(neg_v, Vec2::new(-1.0, 2.0));
    }

    #[test]
    fn test_vec2_perp() {
        let v = Vec2::new(1.0, 0.0);
        let perp = v.perp();
        assert_eq!(perp, Vec2::new(0.0, 1.0));
    }

    #[test]
    fn test_vec2_is_normalized() {
        let v1 = Vec2::new(1.0, 0.0);
        assert!(v1.is_normalized(1e-6));

        let v2 = Vec2::new(3.0, 4.0);
        assert!(!v2.is_normalized(1e-6));

        let v3 = v2.normalize();
        assert!(v3.is_normalized(1e-6));
    }

    #[test]
    fn test_vec2_extend() {
        let v2 = Vec2::new(1.0, 2.0);
        let v3 = v2.extend(3.0);
        assert_eq!(v3.x(), 1.0);
        assert_eq!(v3.y(), 2.0);
        assert_eq!(v3.z(), 3.0);
    }

    // ========== 边界条件测试 ==========

    #[test]
    fn test_vec2_zero_vector() {
        let zero = Vec2::<f32>::ZERO;
        assert_eq!(zero.x(), 0.0);
        assert_eq!(zero.y(), 0.0);
        assert_eq!(zero.length(), 0.0);
    }

    #[test]
    fn test_vec2_normalize_zero() {
        let zero = Vec2::<f32>::ZERO;
        let normalized = zero.normalize();
        assert!(normalized.x().is_nan() || normalized.x() == 0.0);
        assert!(normalized.y().is_nan() || normalized.y() == 0.0);
    }

    #[test]
    fn test_vec2_very_small_vector() {
        let v = Vec2::<f32>::new(1e-20, 1e-20);
        let len = v.length();
        assert!(len.is_finite());
        assert!(len > 0.0);
    }

    #[test]
    fn test_vec2_very_large_vector() {
        let v = Vec2::<f32>::new(1e10, 1e10);
        let len = v.length();
        assert!(len.is_finite());
        assert!(len > 0.0);
    }

    #[test]
    fn test_vec2_orthogonal_dot_product() {
        let x = Vec2::<f32>::X;
        let y = Vec2::<f32>::Y;
        assert_eq!(x.dot(y), 0.0);
    }

    #[test]
    fn test_vec2_scalar_multiply_zero() {
        let v = Vec2::<f32>::new(1.0, 2.0);
        let result = v * 0.0;
        assert_eq!(result, Vec2::ZERO);
    }

    #[test]
    fn test_vec2_scalar_multiply_negative() {
        let v = Vec2::<f32>::new(1.0, 2.0);
        let result = v * -1.0;
        assert_eq!(result, Vec2::new(-1.0, -2.0));
    }

    #[test]
    fn test_vec2_divide_by_one() {
        let v = Vec2::<f32>::new(3.0, 4.0);
        let result = v / 1.0;
        assert_eq!(result, v);
    }

    #[test]
    fn test_vec2_add_zero() {
        let v = Vec2::<f32>::new(1.0, 2.0);
        let result = v + Vec2::ZERO;
        assert_eq!(result, v);
    }

    #[test]
    fn test_vec2_subtract_self() {
        let v = Vec2::<f32>::new(1.0, 2.0);
        let result = v - v;
        assert_eq!(result, Vec2::ZERO);
    }

    #[test]
    fn test_vec2_unit_vector_length() {
        let x = Vec2::<f32>::X;
        let y = Vec2::<f32>::Y;
        assert!((x.length() - 1.0).abs() < 1e-6);
        assert!((y.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_vec2_perp_orthogonal() {
        let v = Vec2::<f32>::new(3.0, 4.0);
        let p = v.perp();
        assert!((v.dot(p)).abs() < 1e-6);
    }

    #[test]
    fn test_vec2_perp_length_preserved() {
        let v = Vec2::<f32>::new(3.0, 4.0);
        let p = v.perp();
        assert!((v.length() - p.length()).abs() < 1e-6);
    }

    #[test]
    fn test_vec2_double_negation() {
        let v = Vec2::<f32>::new(1.0, 2.0);
        let result = -(-v);
        assert_eq!(result, v);
    }

    #[test]
    fn test_vec2_parallel_cross_product() {
        let v = Vec2::<f32>::new(1.0, 2.0);
        let parallel = v * 2.0;
        assert_eq!(v.cross(parallel), 0.0);
    }

    #[test]
    fn test_vec2_antiparallel_cross_product() {
        let v = Vec2::<f32>::new(1.0, 2.0);
        let antiparallel = v * -1.0;
        assert_eq!(v.cross(antiparallel), 0.0);
    }
}
