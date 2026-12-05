//! 原二维点方法与算术；规范Point2声明仍在原Owner模块。
use super::*;

impl<T: Scalar> Point2<T> {
    /// 原点常量
    pub const ORIGIN: Self = Self { inner: XY::ZERO };

    /// 创建新点
    #[inline(always)]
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
    #[inline(always)]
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
    #[inline(always)]
    pub const fn x(&self) -> T {
        self.inner.x
    }

    /// 获取 Y 坐标
    #[inline(always)]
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
    #[inline(always)]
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
    #[inline(always)]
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

    #[inline(always)]
    fn sub(self, other: Point2<T>) -> Vec2<T> {
        Vec2::from_xy(self.inner - other.inner)
    }
}

// 运算符重载：Point2 + Vec2 → Point2
impl<T: Scalar> Add<Vec2<T>> for Point2<T> {
    type Output = Point2<T>;

    #[inline(always)]
    fn add(self, v: Vec2<T>) -> Point2<T> {
        Point2::new(self.inner.x + v.x(), self.inner.y + v.y())
    }
}

// 运算符重载：Point2 - Vec2 → Point2
impl<T: Scalar> Sub<Vec2<T>> for Point2<T> {
    type Output = Point2<T>;

    #[inline(always)]
    fn sub(self, v: Vec2<T>) -> Point2<T> {
        Point2::new(self.inner.x - v.x(), self.inner.y - v.y())
    }
}
