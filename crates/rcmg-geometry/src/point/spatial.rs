//! 原三维点方法与算术；规范Point3声明仍在原Owner模块。
use super::*;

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
