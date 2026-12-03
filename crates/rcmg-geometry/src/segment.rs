//! 线段类型（Segment2 和 Segment3）

use crate::{Point2, Point3};
use rcmg_core::{FloatScalar, Scalar, Vec2, Vec3};

/// 二维线段
///
/// # 语义
///
/// `Segment2<T>` 表示二维空间中的**线段**（有限长度的直线段）。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - CGAL: `Segment_2<K>`
///
/// # 内存布局
///
/// ```text
/// [start: Point2<T>, end: Point2<T>]
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_geometry::{Point2, Segment2};
///
/// let seg = Segment2::new(
///     Point2::new(0.0, 0.0),
///     Point2::new(3.0, 4.0),
/// );
///
/// assert_eq!(seg.length(), 5.0);
/// assert_eq!(seg.midpoint(), Point2::new(1.5, 2.0));
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Segment2<T = f32> {
    /// 起点
    pub start: Point2<T>,
    /// 终点
    pub end: Point2<T>,
}

impl<T: Scalar> Segment2<T> {
    /// 创建新线段
    #[inline]
    pub const fn new(start: Point2<T>, end: Point2<T>) -> Self {
        Self { start, end }
    }

    /// 获取方向向量（未归一化）
    #[inline]
    pub fn direction(&self) -> Vec2<T> {
        self.end - self.start
    }

    /// 长度的平方
    #[inline]
    pub fn length_squared(&self) -> T {
        self.start.distance_squared(&self.end)
    }

    /// 中点
    #[inline]
    pub fn midpoint(&self) -> Point2<T> {
        self.start.midpoint(&self.end)
    }

    /// 获取线段上参数为 t 的点
    ///
    /// t = 0 返回起点，t = 1 返回终点
    #[inline]
    pub fn point_at(&self, t: T) -> Point2<T>
    where
        T: FloatScalar,
    {
        self.start.lerp(&self.end, t)
    }

    /// 反转线段方向
    #[inline]
    pub fn reversed(&self) -> Self {
        Self::new(self.end, self.start)
    }
}

// 浮点数专用方法
impl<T: FloatScalar> Segment2<T> {
    /// 长度
    #[inline]
    pub fn length(&self) -> T {
        self.start.distance(&self.end)
    }

    /// 获取单位方向向量
    #[inline]
    pub fn unit_direction(&self) -> Vec2<T> {
        self.direction().normalize()
    }

    /// 计算点到线段的最近点
    #[inline]
    pub fn closest_point(&self, p: &Point2<T>) -> Point2<T> {
        let v = self.direction();
        let w = *p - self.start;

        let c1 = w.dot(v);
        if c1 <= T::ZERO {
            return self.start;
        }

        let c2 = v.dot(v);
        if c1 >= c2 {
            return self.end;
        }

        let t = c1 / c2;
        self.point_at(t)
    }

    /// 计算点到线段的距离
    #[inline]
    pub fn distance_to_point(&self, p: &Point2<T>) -> T {
        let closest = self.closest_point(p);
        p.distance(&closest)
    }

    /// 判断点是否在线段上（带容差）
    #[inline]
    pub fn contains_point(&self, p: &Point2<T>, epsilon: T) -> bool {
        self.distance_to_point(p) < epsilon
    }
}

/// 三维线段
///
/// # 语义
///
/// `Segment3<T>` 表示三维空间中的**线段**（有限长度的直线段）。
///
/// # 与 OCCT/CGAL 对应关系
///
/// - CGAL: `Segment_3<K>`
///
/// # 内存布局
///
/// ```text
/// [start: Point3<T>, end: Point3<T>]
/// ```
///
/// # 示例
///
/// ```
/// use rcmg_geometry::{Point3, Segment3};
///
/// let seg = Segment3::new(
///     Point3::new(0.0, 0.0, 0.0),
///     Point3::new(3.0, 4.0, 0.0),
/// );
///
/// assert_eq!(seg.length(), 5.0);
/// assert_eq!(seg.midpoint(), Point3::new(1.5, 2.0, 0.0));
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Segment3<T = f32> {
    /// 起点
    pub start: Point3<T>,
    /// 终点
    pub end: Point3<T>,
}

impl<T: Scalar> Segment3<T> {
    /// 创建新线段
    #[inline]
    pub const fn new(start: Point3<T>, end: Point3<T>) -> Self {
        Self { start, end }
    }

    /// 获取方向向量（未归一化）
    #[inline]
    pub fn direction(&self) -> Vec3<T> {
        self.end - self.start
    }

    /// 长度的平方
    #[inline]
    pub fn length_squared(&self) -> T {
        self.start.distance_squared(&self.end)
    }

    /// 中点
    #[inline]
    pub fn midpoint(&self) -> Point3<T> {
        self.start.midpoint(&self.end)
    }

    /// 获取线段上参数为 t 的点
    ///
    /// t = 0 返回起点，t = 1 返回终点
    #[inline]
    pub fn point_at(&self, t: T) -> Point3<T>
    where
        T: FloatScalar,
    {
        self.start.lerp(&self.end, t)
    }

    /// 反转线段方向
    #[inline]
    pub fn reversed(&self) -> Self {
        Self::new(self.end, self.start)
    }
}

// 浮点数专用方法
impl<T: FloatScalar> Segment3<T> {
    /// 长度
    #[inline]
    pub fn length(&self) -> T {
        self.start.distance(&self.end)
    }

    /// 获取单位方向向量
    #[inline]
    pub fn unit_direction(&self) -> Vec3<T> {
        self.direction().normalize()
    }

    /// 计算点到线段的最近点
    #[inline]
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T> {
        let v = self.direction();
        let w = *p - self.start;

        let c1 = w.dot(v);
        if c1 <= T::ZERO {
            return self.start;
        }

        let c2 = v.dot(v);
        if c1 >= c2 {
            return self.end;
        }

        let t = c1 / c2;
        self.point_at(t)
    }

    /// 计算点到线段的距离
    #[inline]
    pub fn distance_to_point(&self, p: &Point3<T>) -> T {
        let closest = self.closest_point(p);
        p.distance(&closest)
    }

    /// 计算两条线段之间的最短距离
    ///
    /// 复用单一公共线段最近点核计算距离
    #[inline]
    pub fn distance_to_segment(&self, other: &Segment3<T>) -> T {
        let (p1, p2) = self.closest_points_to_segment(other);
        p1.distance(&p2)
    }

    /// 计算两条线段之间的最近点对
    ///
    /// 返回 (self 上的最近点, other 上的最近点)。有限、数值可表示的输入见公共核合同；
    /// 需要显式失败及误差区间时使用 `segment_pair::closest_segment_pair_checked`。
    pub fn closest_points_to_segment(&self, other: &Segment3<T>) -> (Point3<T>, Point3<T>) {
        let pair = crate::segment_pair::closest_segment_pair(
            self.start.inner,
            self.end.inner,
            other.start.inner,
            other.end.inner,
        );
        (
            Point3 {
                inner: pair.points[0],
            },
            Point3 {
                inner: pair.points[1],
            },
        )
    }

    /// 判断点是否在线段上（带容差）
    #[inline]
    pub fn contains_point(&self, p: &Point3<T>, epsilon: T) -> bool {
        self.distance_to_point(p) < epsilon
    }
}

#[cfg(test)]
mod tests;
