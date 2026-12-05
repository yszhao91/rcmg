//! 二维轴对齐包围盒。

use crate::Point2;
use rcmg_core::{Scalar, Vec2, XY};

/// 二维轴对齐包围盒，作为草图、工程图和二维空间索引的统一范围类型。
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Box2<T: Scalar = f32> {
    /// 最小点。
    pub min: Point2<T>,
    /// 最大点。
    pub max: Point2<T>,
}

impl<T: Scalar> Box2<T> {
    /// 从已排序的最小点和最大点构造。
    pub const fn new(min: Point2<T>, max: Point2<T>) -> Self {
        Self { min, max }
    }

    /// 从中心和半尺寸构造。
    pub fn from_center_half_extents(center: Point2<T>, half_extents: Vec2<T>) -> Self {
        Self {
            min: center - half_extents,
            max: center + half_extents,
        }
    }

    /// 计算点集的最小包围盒。
    pub fn from_points(points: &[Point2<T>]) -> Option<Self> {
        let first = *points.first()?;
        let mut minimum = first.inner;
        let mut maximum = first.inner;
        for point in &points[1..] {
            minimum.x = minimum.x.min(point.inner.x);
            minimum.y = minimum.y.min(point.inner.y);
            maximum.x = maximum.x.max(point.inner.x);
            maximum.y = maximum.y.max(point.inner.y);
        }
        Some(Self {
            min: Point2::from_xy(minimum),
            max: Point2::from_xy(maximum),
        })
    }

    /// 中心点。
    pub fn center(&self) -> Point2<T> {
        Point2::from_xy((self.min.inner + self.max.inner) * T::from_f32(0.5))
    }

    /// 完整尺寸。
    pub fn size(&self) -> Vec2<T> {
        Vec2::from_xy(self.max.inner - self.min.inner)
    }

    /// 面积。
    pub fn area(&self) -> T {
        let size = self.size();
        size.x() * size.y()
    }

    /// 周长。
    pub fn perimeter(&self) -> T {
        let size = self.size();
        T::from_f32(2.0) * (size.x() + size.y())
    }

    /// 包含点，包括边界。
    #[inline(always)]
    pub fn contains(&self, point: &Point2<T>) -> bool {
        point.inner.x >= self.min.inner.x
            && point.inner.x <= self.max.inner.x
            && point.inner.y >= self.min.inner.y
            && point.inner.y <= self.max.inner.y
    }

    /// 完全包含另一个包围盒。
    pub fn contains_box(&self, other: &Self) -> bool {
        self.min.inner.x <= other.min.inner.x
            && self.min.inner.y <= other.min.inner.y
            && self.max.inner.x >= other.max.inner.x
            && self.max.inner.y >= other.max.inner.y
    }

    /// 与另一个包围盒相交，包括边界接触。
    pub fn intersects(&self, other: &Self) -> bool {
        self.min.inner.x <= other.max.inner.x
            && self.max.inner.x >= other.min.inner.x
            && self.min.inner.y <= other.max.inner.y
            && self.max.inner.y >= other.min.inner.y
    }

    /// 最小并集包围盒。
    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: Point2::from_xy(XY::new(
                self.min.x().min(other.min.x()),
                self.min.y().min(other.min.y()),
            )),
            max: Point2::from_xy(XY::new(
                self.max.x().max(other.max.x()),
                self.max.y().max(other.max.y()),
            )),
        }
    }

    /// 相交范围。
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        self.intersects(other).then(|| Self {
            min: Point2::from_xy(XY::new(
                self.min.x().max(other.min.x()),
                self.min.y().max(other.min.y()),
            )),
            max: Point2::from_xy(XY::new(
                self.max.x().min(other.max.x()),
                self.max.y().min(other.max.y()),
            )),
        })
    }

    /// 四向扩张固定距离。
    pub fn expand(&self, distance: T) -> Self {
        let offset = Vec2::new(distance, distance);
        Self {
            min: self.min - offset,
            max: self.max + offset,
        }
    }

    /// 离给定点最近的盒内点。
    #[inline(always)]
    pub fn closest_point(&self, point: &Point2<T>) -> Point2<T> {
        Point2::new(
            point.x().max(self.min.x()).min(self.max.x()),
            point.y().max(self.min.y()).min(self.max.y()),
        )
    }

    /// 浮点点到闭包围盒的平方距离；坐标为m时返回m²，盒内为零。
    /// 沿Point2浮点度量合同，中间差/平方/和须可表示；不隐式推广到无符号减法。
    #[inline(always)]
    pub fn distance_squared_to_point(&self, point: &Point2<T>) -> T
    where
        T: rcmg_core::FloatScalar,
    {
        point.distance_squared(&self.closest_point(point))
    }
}
