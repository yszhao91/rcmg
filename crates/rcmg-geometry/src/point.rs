//! 点类型（Point2 和 Point3）

use core::ops::{Add, Sub};
use rcmg_core::{FloatScalar, Scalar, Vec2, Vec3, XY, XYZ};

/// 二维点（表示位置）
///
/// # 语义
///
/// `Point2<T>` 表示二维空间中的**点**（位置），与 `Vec2<T>`（位移）语义不同。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - OCCT: `gp_Pnt2d`
/// - CGAL: `Point_2<K>`
///
/// # 运算符语义
///
/// - `Point2 - Point2 → Vec2` - 两点相减得位移
/// - `Point2 + Vec2 → Point2` - 点沿向量平移
/// - `Point2 - Vec2 → Point2` - 点沿向量反向平移
/// - `Point2 + Point2` - ❌ 编译错误（两个位置相加无意义）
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
/// use rcmg_geometry::Point2;
/// use rcmg_core::Vec2;
///
/// let p1 = Point2::new(1.0, 2.0);
/// let p2 = Point2::new(4.0, 6.0);
///
/// // 两点相减得向量
/// let v: Vec2<f32> = p2 - p1;
/// assert_eq!(v.x(), 3.0);
/// assert_eq!(v.y(), 4.0);
///
/// // 点沿向量平移
/// let p3 = p1 + v;
/// assert_eq!(p3.x(), 4.0);
/// assert_eq!(p3.y(), 6.0);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Point2<T = f32> {
    pub(crate) inner: XY<T>,
}

impl<T: Scalar> Point2<T> {
    /// 原点常量
    pub const ORIGIN: Self = Self { inner: XY::ZERO };

    /// 创建新点
    #[inline]
    pub const fn new(x: T, y: T) -> Self {
        Self {
            inner: XY::new(x, y),
        }
    }

    /// 原点
    #[inline]
    pub fn origin() -> Self {
        Self { inner: XY::ZERO }
    }

    /// 从 XY 创建点
    #[inline]
    pub const fn from_xy(xy: XY<T>) -> Self {
        Self { inner: xy }
    }

    /// 从 Vec2 创建点（将向量视为从原点出发的位移）
    #[inline]
    pub fn from_vec(v: Vec2<T>) -> Self {
        Self::new(v.x(), v.y())
    }

    /// 转换为 Vec2（从原点到该点的位移）
    #[inline]
    pub fn to_vec(&self) -> Vec2<T> {
        Vec2::new(self.inner.x, self.inner.y)
    }

    /// 获取 X 坐标
    #[inline]
    pub const fn x(&self) -> T {
        self.inner.x
    }

    /// 获取 Y 坐标
    #[inline]
    pub const fn y(&self) -> T {
        self.inner.y
    }

    /// 设置 X 坐标
    #[inline]
    pub fn set_x(&mut self, x: T) {
        self.inner.x = x;
    }

    /// 设置 Y 坐标
    #[inline]
    pub fn set_y(&mut self, y: T) {
        self.inner.y = y;
    }

    /// 计算到另一点的距离平方
    #[inline]
    pub fn distance_squared(&self, other: &Point2<T>) -> T {
        (self.inner - other.inner).length_squared()
    }

    /// 计算中点
    #[inline]
    pub fn midpoint(&self, other: &Point2<T>) -> Point2<T> {
        Point2::from_xy((self.inner + other.inner) * T::from_f32(0.5))
    }

    /// 线性插值
    ///
    /// lerp(a, b, t) = (1-t)a + tb
    #[inline]
    pub fn lerp(&self, other: &Point2<T>, t: T) -> Point2<T>
    where
        T: FloatScalar,
    {
        Point2::from_xy(self.inner.lerp(other.inner, t))
    }
}

// 浮点数专用方法
impl<T: FloatScalar> Point2<T> {
    /// 计算到另一点的距离
    #[inline]
    pub fn distance(&self, other: &Point2<T>) -> T {
        (self.inner - other.inner).length()
    }
}

// 运算符重载：Point2 - Point2 → Vec2
impl<T: Scalar> Sub for Point2<T> {
    type Output = Vec2<T>;

    #[inline]
    fn sub(self, other: Point2<T>) -> Vec2<T> {
        Vec2::from_xy(self.inner - other.inner)
    }
}

// 运算符重载：Point2 + Vec2 → Point2
impl<T: Scalar> Add<Vec2<T>> for Point2<T> {
    type Output = Point2<T>;

    #[inline]
    fn add(self, v: Vec2<T>) -> Point2<T> {
        Point2::new(self.inner.x + v.x(), self.inner.y + v.y())
    }
}

// 运算符重载：Point2 - Vec2 → Point2
impl<T: Scalar> Sub<Vec2<T>> for Point2<T> {
    type Output = Point2<T>;

    #[inline]
    fn sub(self, v: Vec2<T>) -> Point2<T> {
        Point2::new(self.inner.x - v.x(), self.inner.y - v.y())
    }
}

/// 三维点（表示位置）
///
/// # 语义
///
/// `Point3<T>` 表示三维空间中的**点**（位置），与 `Vec3<T>`（位移）语义不同。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - OCCT: `gp_Pnt`
/// - CGAL: `Point_3<K>`
///
/// # 运算符语义
///
/// - `Point3 - Point3 → Vec3` - 两点相减得位移
/// - `Point3 + Vec3 → Point3` - 点沿向量平移
/// - `Point3 - Vec3 → Point3` - 点沿向量反向平移
/// - `Point3 + Point3` - ❌ 编译错误（两个位置相加无意义）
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
/// use rcmg_geometry::Point3;
/// use rcmg_core::Vec3;
///
/// let p1 = Point3::new(1.0, 2.0, 3.0);
/// let p2 = Point3::new(4.0, 6.0, 9.0);
///
/// // 两点相减得向量
/// let v: Vec3<f32> = p2 - p1;
/// assert_eq!(v.x(), 3.0);
/// assert_eq!(v.y(), 4.0);
/// assert_eq!(v.z(), 6.0);
///
/// // 点沿向量平移
/// let p3 = p1 + v;
/// assert_eq!(p3.x(), 4.0);
/// assert_eq!(p3.y(), 6.0);
/// assert_eq!(p3.z(), 9.0);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Point3<T = f32> {
    pub(crate) inner: XYZ<T>,
}

impl<T: Scalar> Point3<T> {
    /// 原点常量
    pub const ORIGIN: Self = Self { inner: XYZ::ZERO };

    /// 创建新点
    #[inline]
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self {
            inner: XYZ::new(x, y, z),
        }
    }

    /// 原点
    #[inline]
    pub fn origin() -> Self {
        Self { inner: XYZ::ZERO }
    }

    /// 从 XYZ 创建点
    #[inline]
    pub const fn from_xyz(xyz: XYZ<T>) -> Self {
        Self { inner: xyz }
    }

    /// 从 Vec3 创建点（将向量视为从原点出发的位移）
    #[inline]
    pub fn from_vec(v: Vec3<T>) -> Self {
        Self::new(v.x(), v.y(), v.z())
    }

    /// 转换为 Vec3（从原点到该点的位移）
    #[inline]
    pub fn to_vec(&self) -> Vec3<T> {
        Vec3::new(self.inner.x, self.inner.y, self.inner.z)
    }

    /// 获取 X 坐标
    #[inline]
    pub const fn x(&self) -> T {
        self.inner.x
    }

    /// 获取 Y 坐标
    #[inline]
    pub const fn y(&self) -> T {
        self.inner.y
    }

    /// 获取 Z 坐标
    #[inline]
    pub const fn z(&self) -> T {
        self.inner.z
    }

    /// 设置 X 坐标
    #[inline]
    pub fn set_x(&mut self, x: T) {
        self.inner.x = x;
    }

    /// 设置 Y 坐标
    #[inline]
    pub fn set_y(&mut self, y: T) {
        self.inner.y = y;
    }

    /// 设置 Z 坐标
    #[inline]
    pub fn set_z(&mut self, z: T) {
        self.inner.z = z;
    }

    /// 计算到另一点的距离平方
    #[inline]
    pub fn distance_squared(&self, other: &Point3<T>) -> T {
        (self.inner - other.inner).length_squared()
    }

    /// 计算中点
    #[inline]
    pub fn midpoint(&self, other: &Point3<T>) -> Point3<T> {
        Point3::from_xyz((self.inner + other.inner) * T::from_f32(0.5))
    }

    /// 线性插值
    ///
    /// lerp(a, b, t) = (1-t)a + tb
    #[inline]
    pub fn lerp(&self, other: &Point3<T>, t: T) -> Point3<T>
    where
        T: FloatScalar,
    {
        Point3::from_xyz(self.inner.lerp(other.inner, t))
    }

    /// 重心坐标
    ///
    /// 计算点 p 相对于三角形 (p1, p2, p3) 的重心坐标 (u, v, w)
    /// 满足：p = u*p1 + v*p2 + w*p3，且 u + v + w = 1
    #[inline]
    pub fn barycentric(p1: &Point3<T>, p2: &Point3<T>, p3: &Point3<T>, p: &Point3<T>) -> (T, T, T) {
        let v0 = p2.inner - p1.inner;
        let v1 = p3.inner - p1.inner;
        let v2 = p.inner - p1.inner;

        let d00 = v0.dot(v0);
        let d01 = v0.dot(v1);
        let d11 = v1.dot(v1);
        let d20 = v2.dot(v0);
        let d21 = v2.dot(v1);

        let denom = d00 * d11 - d01 * d01;
        let v = (d11 * d20 - d01 * d21) / denom;
        let w = (d00 * d21 - d01 * d20) / denom;
        let u = T::ONE - v - w;

        (u, v, w)
    }
}

// 浮点数专用方法
impl<T: FloatScalar> Point3<T> {
    /// 计算到另一点的距离
    #[inline]
    pub fn distance(&self, other: &Point3<T>) -> T {
        (self.inner - other.inner).length()
    }
}

// 运算符重载：Point3 - Point3 → Vec3
impl<T: Scalar> Sub for Point3<T> {
    type Output = Vec3<T>;

    #[inline]
    fn sub(self, other: Point3<T>) -> Vec3<T> {
        Vec3::from_xyz(self.inner - other.inner)
    }
}

// 运算符重载：Point3 + Vec3 → Point3
impl<T: Scalar> Add<Vec3<T>> for Point3<T> {
    type Output = Point3<T>;

    #[inline]
    fn add(self, v: Vec3<T>) -> Point3<T> {
        Point3::new(
            self.inner.x + v.x(),
            self.inner.y + v.y(),
            self.inner.z + v.z(),
        )
    }
}

// 运算符重载：Point3 - Vec3 → Point3
impl<T: Scalar> Sub<Vec3<T>> for Point3<T> {
    type Output = Point3<T>;

    #[inline]
    fn sub(self, v: Vec3<T>) -> Point3<T> {
        Point3::new(
            self.inner.x - v.x(),
            self.inner.y - v.y(),
            self.inner.z - v.z(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point2_creation() {
        let p = Point2::new(1.0, 2.0);
        assert_eq!(p.x(), 1.0);
        assert_eq!(p.y(), 2.0);
    }

    #[test]
    fn test_point2_origin() {
        let p = Point2::<f32>::origin();
        assert_eq!(p.x(), 0.0);
        assert_eq!(p.y(), 0.0);
    }

    #[test]
    fn test_point2_operators() {
        let p1 = Point2::new(1.0, 2.0);
        let p2 = Point2::new(4.0, 6.0);

        // Point2 - Point2 → Vec2
        let v: Vec2<f32> = p2 - p1;
        assert_eq!(v.x(), 3.0);
        assert_eq!(v.y(), 4.0);

        // Point2 + Vec2 → Point2
        let p3 = p1 + v;
        assert_eq!(p3.x(), 4.0);
        assert_eq!(p3.y(), 6.0);

        // Point2 - Vec2 → Point2
        let p4 = p2 - v;
        assert_eq!(p4.x(), 1.0);
        assert_eq!(p4.y(), 2.0);
    }

    #[test]
    fn test_point2_distance() {
        let p1 = Point2::new(0.0, 0.0);
        let p2 = Point2::new(3.0, 4.0);
        assert_eq!(p1.distance(&p2), 5.0);
        assert_eq!(p1.distance_squared(&p2), 25.0);
    }

    #[test]
    fn test_point2_midpoint() {
        let p1 = Point2::new(0.0, 0.0);
        let p2 = Point2::new(4.0, 6.0);
        let mid = p1.midpoint(&p2);
        assert_eq!(mid.x(), 2.0);
        assert_eq!(mid.y(), 3.0);
    }

    #[test]
    fn test_point3_creation() {
        let p = Point3::new(1.0, 2.0, 3.0);
        assert_eq!(p.x(), 1.0);
        assert_eq!(p.y(), 2.0);
        assert_eq!(p.z(), 3.0);
    }

    #[test]
    fn test_point3_origin() {
        let p = Point3::<f32>::origin();
        assert_eq!(p.x(), 0.0);
        assert_eq!(p.y(), 0.0);
        assert_eq!(p.z(), 0.0);
    }

    #[test]
    fn test_point3_operators() {
        let p1 = Point3::new(1.0, 2.0, 3.0);
        let p2 = Point3::new(4.0, 6.0, 9.0);

        // Point3 - Point3 → Vec3
        let v: Vec3<f32> = p2 - p1;
        assert_eq!(v.x(), 3.0);
        assert_eq!(v.y(), 4.0);
        assert_eq!(v.z(), 6.0);

        // Point3 + Vec3 → Point3
        let p3 = p1 + v;
        assert_eq!(p3.x(), 4.0);
        assert_eq!(p3.y(), 6.0);
        assert_eq!(p3.z(), 9.0);

        // Point3 - Vec3 → Point3
        let p4 = p2 - v;
        assert_eq!(p4.x(), 1.0);
        assert_eq!(p4.y(), 2.0);
        assert_eq!(p4.z(), 3.0);
    }

    #[test]
    fn test_point3_distance() {
        let p1 = Point3::new(0.0, 0.0, 0.0);
        let p2 = Point3::new(3.0, 4.0, 0.0);
        assert_eq!(p1.distance(&p2), 5.0);
        assert_eq!(p1.distance_squared(&p2), 25.0);
    }

    #[test]
    fn test_point3_midpoint() {
        let p1 = Point3::new(0.0, 0.0, 0.0);
        let p2 = Point3::new(4.0, 6.0, 8.0);
        let mid = p1.midpoint(&p2);
        assert_eq!(mid.x(), 2.0);
        assert_eq!(mid.y(), 3.0);
        assert_eq!(mid.z(), 4.0);
    }

    #[test]
    fn test_point3_barycentric() {
        let p1 = Point3::new(0.0, 0.0, 0.0);
        let p2 = Point3::new(1.0, 0.0, 0.0);
        let p3 = Point3::new(0.0, 1.0, 0.0);
        let p = Point3::new(0.25, 0.25, 0.0);

        let (u, v, w) = Point3::barycentric(&p1, &p2, &p3, &p);

        // 验证重心坐标和为 1
        assert!((u + v + w - 1.0).abs() < 1e-6);

        // 验证重心坐标重建点
        let reconstructed = Point3::new(
            u * p1.x() + v * p2.x() + w * p3.x(),
            u * p1.y() + v * p2.y() + w * p3.y(),
            u * p1.z() + v * p2.z() + w * p3.z(),
        );
        assert!((reconstructed.x() - p.x()).abs() < 1e-6);
        assert!((reconstructed.y() - p.y()).abs() < 1e-6);
        assert!((reconstructed.z() - p.z()).abs() < 1e-6);
    }

    #[test]
    fn test_point2_distance_to_self() {
        let p = Point2::new(1.0, 2.0);
        assert_eq!(p.distance(&p), 0.0);
        assert_eq!(p.distance_squared(&p), 0.0);
    }

    #[test]
    fn test_point3_distance_to_self() {
        let p = Point3::new(1.0, 2.0, 3.0);
        assert_eq!(p.distance(&p), 0.0);
        assert_eq!(p.distance_squared(&p), 0.0);
    }

    #[test]
    fn test_point2_lerp_endpoints() {
        let p1 = Point2::new(0.0, 0.0);
        let p2 = Point2::new(4.0, 6.0);
        assert_eq!(p1.lerp(&p2, 0.0), p1);
        assert_eq!(p1.lerp(&p2, 1.0), p2);
    }

    #[test]
    fn test_point3_lerp_endpoints() {
        let p1 = Point3::new(0.0, 0.0, 0.0);
        let p2 = Point3::new(4.0, 6.0, 8.0);
        assert_eq!(p1.lerp(&p2, 0.0), p1);
        assert_eq!(p1.lerp(&p2, 1.0), p2);
    }

    #[test]
    fn test_point2_midpoint_same_point() {
        let p = Point2::new(1.0, 2.0);
        let mid = p.midpoint(&p);
        assert_eq!(mid, p);
    }

    #[test]
    fn test_point3_midpoint_same_point() {
        let p = Point3::new(1.0, 2.0, 3.0);
        let mid = p.midpoint(&p);
        assert_eq!(mid, p);
    }
}
