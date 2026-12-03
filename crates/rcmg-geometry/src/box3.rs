//! 三维轴对齐包围盒（AABB）
//!
//! 提供包围盒的创建、查询和操作功能

use crate::Point3;
use rcmg_core::{Scalar, Vec3, XYZ};

/// 三维轴对齐包围盒（Axis-Aligned Bounding Box）
///
/// 使用最小点和最大点表示的包围盒，所有边都与坐标轴平行。
/// 这是最常用的包围盒类型，用于碰撞检测、空间查询等场景。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::{Box3, Point3};
///
/// let min = Point3::new(0.0, 0.0, 0.0);
/// let max = Point3::new(1.0, 1.0, 1.0);
/// let bbox = Box3::new(min, max);
///
/// assert_eq!(bbox.volume(), 1.0);
/// assert!(bbox.contains(&Point3::new(0.5, 0.5, 0.5)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box3<T: Scalar = f32> {
    /// 最小点（左下后角）
    pub min: Point3<T>,
    /// 最大点（右上前角）
    pub max: Point3<T>,
}

impl<T: Scalar> Box3<T> {
    /// 创建新的包围盒
    ///
    /// # 参数
    ///
    /// * `min` - 最小点
    /// * `max` - 最大点
    ///
    /// # 注意
    ///
    /// 不会自动调整 min 和 max 的顺序，调用者需要确保 min <= max
    pub fn new(min: Point3<T>, max: Point3<T>) -> Self {
        Self { min, max }
    }

    /// 从中心点和半尺寸创建包围盒
    ///
    /// # 参数
    ///
    /// * `center` - 中心点
    /// * `half_extents` - 半尺寸（从中心到边界的距离）
    pub fn from_center_half_extents(center: Point3<T>, half_extents: Vec3<T>) -> Self {
        Self {
            min: center - half_extents,
            max: center + half_extents,
        }
    }

    /// 从中心点和尺寸创建包围盒
    ///
    /// # 参数
    ///
    /// * `center` - 中心点
    /// * `size` - 完整尺寸（长宽高）
    pub fn from_center_size(center: Point3<T>, size: Vec3<T>) -> Self {
        let half = size * T::from_f32(0.5);
        Self::from_center_half_extents(center, half)
    }

    /// 从点集创建最小包围盒
    ///
    /// # 参数
    ///
    /// * `points` - 点集
    ///
    /// # 返回
    ///
    /// 如果点集为空，返回 None
    pub fn from_points(points: &[Point3<T>]) -> Option<Self> {
        if points.is_empty() {
            return None;
        }

        let mut min = points[0].inner;
        let mut max = points[0].inner;

        for point in &points[1..] {
            min.x = min.x.min(point.inner.x);
            min.y = min.y.min(point.inner.y);
            min.z = min.z.min(point.inner.z);
            max.x = max.x.max(point.inner.x);
            max.y = max.y.max(point.inner.y);
            max.z = max.z.max(point.inner.z);
        }

        Some(Self {
            min: Point3::from_xyz(min),
            max: Point3::from_xyz(max),
        })
    }

    /// 获取中心点
    pub fn center(&self) -> Point3<T> {
        Point3::from_xyz((self.min.inner + self.max.inner) * T::from_f32(0.5))
    }

    /// 获取尺寸（长宽高）
    pub fn size(&self) -> Vec3<T> {
        Vec3::from_xyz(self.max.inner - self.min.inner)
    }

    /// 获取半尺寸（从中心到边界的距离）
    pub fn half_extents(&self) -> Vec3<T> {
        self.size() * T::from_f32(0.5)
    }

    /// 获取体积
    pub fn volume(&self) -> T {
        let size = self.size();
        size.x() * size.y() * size.z()
    }

    /// 获取表面积
    pub fn surface_area(&self) -> T {
        let size = self.size();
        let two = T::from_f32(2.0);
        two * (size.x() * size.y() + size.y() * size.z() + size.z() * size.x())
    }

    /// 判断点是否在包围盒内（包含边界）
    pub fn contains(&self, point: &Point3<T>) -> bool {
        point.inner.x >= self.min.inner.x
            && point.inner.x <= self.max.inner.x
            && point.inner.y >= self.min.inner.y
            && point.inner.y <= self.max.inner.y
            && point.inner.z >= self.min.inner.z
            && point.inner.z <= self.max.inner.z
    }

    /// 判断点是否在包围盒内（不包含边界）
    pub fn contains_exclusive(&self, point: &Point3<T>) -> bool {
        point.inner.x > self.min.inner.x
            && point.inner.x < self.max.inner.x
            && point.inner.y > self.min.inner.y
            && point.inner.y < self.max.inner.y
            && point.inner.z > self.min.inner.z
            && point.inner.z < self.max.inner.z
    }

    /// 判断是否与另一个包围盒相交（包含边界）
    pub fn intersects(&self, other: &Self) -> bool {
        self.min.inner.x <= other.max.inner.x
            && self.max.inner.x >= other.min.inner.x
            && self.min.inner.y <= other.max.inner.y
            && self.max.inner.y >= other.min.inner.y
            && self.min.inner.z <= other.max.inner.z
            && self.max.inner.z >= other.min.inner.z
    }

    /// 判断是否完全包含另一个包围盒
    pub fn contains_box(&self, other: &Self) -> bool {
        self.min.inner.x <= other.min.inner.x
            && self.min.inner.y <= other.min.inner.y
            && self.min.inner.z <= other.min.inner.z
            && self.max.inner.x >= other.max.inner.x
            && self.max.inner.y >= other.max.inner.y
            && self.max.inner.z >= other.max.inner.z
    }

    /// 扩展包围盒以包含指定点
    pub fn expand_to_include(&mut self, point: &Point3<T>) {
        self.min.inner.x = self.min.inner.x.min(point.inner.x);
        self.min.inner.y = self.min.inner.y.min(point.inner.y);
        self.min.inner.z = self.min.inner.z.min(point.inner.z);
        self.max.inner.x = self.max.inner.x.max(point.inner.x);
        self.max.inner.y = self.max.inner.y.max(point.inner.y);
        self.max.inner.z = self.max.inner.z.max(point.inner.z);
    }

    /// 扩展包围盒以包含另一个包围盒
    pub fn expand_to_include_box(&mut self, other: &Self) {
        self.min.inner.x = self.min.inner.x.min(other.min.inner.x);
        self.min.inner.y = self.min.inner.y.min(other.min.inner.y);
        self.min.inner.z = self.min.inner.z.min(other.min.inner.z);
        self.max.inner.x = self.max.inner.x.max(other.max.inner.x);
        self.max.inner.y = self.max.inner.y.max(other.max.inner.y);
        self.max.inner.z = self.max.inner.z.max(other.max.inner.z);
    }

    /// 计算与另一个包围盒的交集
    ///
    /// # 返回
    ///
    /// 如果两个包围盒不相交，返回 None
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        if !self.intersects(other) {
            return None;
        }

        Some(Self {
            min: Point3::from_xyz(XYZ {
                x: self.min.inner.x.max(other.min.inner.x),
                y: self.min.inner.y.max(other.min.inner.y),
                z: self.min.inner.z.max(other.min.inner.z),
            }),
            max: Point3::from_xyz(XYZ {
                x: self.max.inner.x.min(other.max.inner.x),
                y: self.max.inner.y.min(other.max.inner.y),
                z: self.max.inner.z.min(other.max.inner.z),
            }),
        })
    }

    /// 计算与另一个包围盒的并集（最小包围盒）
    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: Point3::from_xyz(XYZ {
                x: self.min.inner.x.min(other.min.inner.x),
                y: self.min.inner.y.min(other.min.inner.y),
                z: self.min.inner.z.min(other.min.inner.z),
            }),
            max: Point3::from_xyz(XYZ {
                x: self.max.inner.x.max(other.max.inner.x),
                y: self.max.inner.y.max(other.max.inner.y),
                z: self.max.inner.z.max(other.max.inner.z),
            }),
        }
    }

    /// 按指定距离扩展包围盒（所有方向）
    pub fn expand(&self, distance: T) -> Self {
        let offset = Vec3::from_xyz(XYZ {
            x: distance,
            y: distance,
            z: distance,
        });
        Self {
            min: self.min - offset,
            max: self.max + offset,
        }
    }

    /// 获取包围盒的8个顶点
    pub fn vertices(&self) -> [Point3<T>; 8] {
        [
            self.min,
            Point3::from_xyz(XYZ {
                x: self.max.inner.x,
                y: self.min.inner.y,
                z: self.min.inner.z,
            }),
            Point3::from_xyz(XYZ {
                x: self.max.inner.x,
                y: self.max.inner.y,
                z: self.min.inner.z,
            }),
            Point3::from_xyz(XYZ {
                x: self.min.inner.x,
                y: self.max.inner.y,
                z: self.min.inner.z,
            }),
            Point3::from_xyz(XYZ {
                x: self.min.inner.x,
                y: self.min.inner.y,
                z: self.max.inner.z,
            }),
            Point3::from_xyz(XYZ {
                x: self.max.inner.x,
                y: self.min.inner.y,
                z: self.max.inner.z,
            }),
            self.max,
            Point3::from_xyz(XYZ {
                x: self.min.inner.x,
                y: self.max.inner.y,
                z: self.max.inner.z,
            }),
        ]
    }

    /// 计算点到包围盒的最近点
    pub fn closest_point(&self, point: &Point3<T>) -> Point3<T> {
        Point3::from_xyz(XYZ {
            x: point.inner.x.max(self.min.inner.x).min(self.max.inner.x),
            y: point.inner.y.max(self.min.inner.y).min(self.max.inner.y),
            z: point.inner.z.max(self.min.inner.z).min(self.max.inner.z),
        })
    }

    /// 计算点到包围盒的距离（如果点在盒内，返回0）
    pub fn distance_to_point(&self, point: &Point3<T>) -> T
    where
        T: rcmg_core::FloatScalar,
    {
        let closest = self.closest_point(point);
        closest.distance(point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_box3_new() {
        let min = Point3::new(0.0, 0.0, 0.0);
        let max = Point3::new(1.0, 1.0, 1.0);
        let bbox = Box3::new(min, max);

        assert_eq!(bbox.min, min);
        assert_eq!(bbox.max, max);
    }

    #[test]
    fn test_box3_from_center_half_extents() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let half_extents = Vec3::new(1.0, 1.0, 1.0);
        let bbox = Box3::from_center_half_extents(center, half_extents);

        assert_eq!(bbox.min, Point3::new(-1.0, -1.0, -1.0));
        assert_eq!(bbox.max, Point3::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_box3_from_center_size() {
        let center = Point3::new(0.0, 0.0, 0.0);
        let size = Vec3::new(2.0, 2.0, 2.0);
        let bbox = Box3::from_center_size(center, size);

        assert_eq!(bbox.min, Point3::new(-1.0, -1.0, -1.0));
        assert_eq!(bbox.max, Point3::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_box3_from_points() {
        let points = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 2.0, 3.0),
            Point3::new(-1.0, -2.0, -3.0),
        ];
        let bbox = Box3::from_points(&points).unwrap();

        assert_eq!(bbox.min, Point3::new(-1.0, -2.0, -3.0));
        assert_eq!(bbox.max, Point3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_box3_from_points_empty() {
        let points: Vec<Point3<f32>> = vec![];
        let bbox = Box3::from_points(&points);

        assert!(bbox.is_none());
    }

    #[test]
    fn test_box3_center() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 2.0, 2.0));
        let center = bbox.center();

        assert_eq!(center, Point3::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_box3_size() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 3.0, 4.0));
        let size = bbox.size();

        assert_eq!(size, Vec3::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn test_box3_half_extents() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 3.0, 4.0));
        let half = bbox.half_extents();

        assert_eq!(half, Vec3::new(1.0, 1.5, 2.0));
    }

    #[test]
    fn test_box3_volume() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 3.0, 4.0));
        assert_relative_eq!(bbox.volume(), 24.0);
    }

    #[test]
    fn test_box3_surface_area() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 3.0, 4.0));
        // 2 * (2*3 + 3*4 + 4*2) = 2 * (6 + 12 + 8) = 52
        assert_relative_eq!(bbox.surface_area(), 52.0);
    }

    #[test]
    fn test_box3_contains() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));

        assert!(bbox.contains(&Point3::new(0.5, 0.5, 0.5)));
        assert!(bbox.contains(&Point3::new(0.0, 0.0, 0.0))); // 边界
        assert!(bbox.contains(&Point3::new(1.0, 1.0, 1.0))); // 边界
        assert!(!bbox.contains(&Point3::new(1.1, 0.5, 0.5)));
        assert!(!bbox.contains(&Point3::new(-0.1, 0.5, 0.5)));
    }

    #[test]
    fn test_box3_contains_exclusive() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));

        assert!(bbox.contains_exclusive(&Point3::new(0.5, 0.5, 0.5)));
        assert!(!bbox.contains_exclusive(&Point3::new(0.0, 0.0, 0.0))); // 边界
        assert!(!bbox.contains_exclusive(&Point3::new(1.0, 1.0, 1.0))); // 边界
    }

    #[test]
    fn test_box3_intersects() {
        let bbox1 = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));
        let bbox2 = Box3::new(Point3::new(0.5, 0.5, 0.5), Point3::new(1.5, 1.5, 1.5));
        let bbox3 = Box3::new(Point3::new(2.0, 2.0, 2.0), Point3::new(3.0, 3.0, 3.0));

        assert!(bbox1.intersects(&bbox2));
        assert!(bbox2.intersects(&bbox1));
        assert!(!bbox1.intersects(&bbox3));
    }

    #[test]
    fn test_box3_contains_box() {
        let bbox1 = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 2.0, 2.0));
        let bbox2 = Box3::new(Point3::new(0.5, 0.5, 0.5), Point3::new(1.5, 1.5, 1.5));
        let bbox3 = Box3::new(Point3::new(1.0, 1.0, 1.0), Point3::new(3.0, 3.0, 3.0));

        assert!(bbox1.contains_box(&bbox2));
        assert!(!bbox1.contains_box(&bbox3));
        assert!(!bbox2.contains_box(&bbox1));
    }

    #[test]
    fn test_box3_expand_to_include() {
        let mut bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));
        bbox.expand_to_include(&Point3::new(2.0, 2.0, 2.0));

        assert_eq!(bbox.max, Point3::new(2.0, 2.0, 2.0));

        bbox.expand_to_include(&Point3::new(-1.0, -1.0, -1.0));
        assert_eq!(bbox.min, Point3::new(-1.0, -1.0, -1.0));
    }

    #[test]
    fn test_box3_expand_to_include_box() {
        let mut bbox1 = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));
        let bbox2 = Box3::new(Point3::new(0.5, 0.5, 0.5), Point3::new(2.0, 2.0, 2.0));

        bbox1.expand_to_include_box(&bbox2);
        assert_eq!(bbox1.min, Point3::new(0.0, 0.0, 0.0));
        assert_eq!(bbox1.max, Point3::new(2.0, 2.0, 2.0));
    }

    #[test]
    fn test_box3_intersection() {
        let bbox1 = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(2.0, 2.0, 2.0));
        let bbox2 = Box3::new(Point3::new(1.0, 1.0, 1.0), Point3::new(3.0, 3.0, 3.0));
        let bbox3 = Box3::new(Point3::new(3.0, 3.0, 3.0), Point3::new(4.0, 4.0, 4.0));

        let intersection = bbox1.intersection(&bbox2).unwrap();
        assert_eq!(intersection.min, Point3::new(1.0, 1.0, 1.0));
        assert_eq!(intersection.max, Point3::new(2.0, 2.0, 2.0));

        assert!(bbox1.intersection(&bbox3).is_none());
    }

    #[test]
    fn test_box3_union() {
        let bbox1 = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));
        let bbox2 = Box3::new(Point3::new(0.5, 0.5, 0.5), Point3::new(2.0, 2.0, 2.0));

        let union = bbox1.union(&bbox2);
        assert_eq!(union.min, Point3::new(0.0, 0.0, 0.0));
        assert_eq!(union.max, Point3::new(2.0, 2.0, 2.0));
    }

    #[test]
    fn test_box3_expand() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));
        let expanded = bbox.expand(0.5);

        assert_eq!(expanded.min, Point3::new(-0.5, -0.5, -0.5));
        assert_eq!(expanded.max, Point3::new(1.5, 1.5, 1.5));
    }

    #[test]
    fn test_box3_vertices() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));
        let vertices = bbox.vertices();

        assert_eq!(vertices.len(), 8);
        assert!(vertices.contains(&Point3::new(0.0, 0.0, 0.0)));
        assert!(vertices.contains(&Point3::new(1.0, 1.0, 1.0)));
    }

    #[test]
    fn test_box3_closest_point() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));

        // 点在盒内
        let p1 = Point3::new(0.5, 0.5, 0.5);
        assert_eq!(bbox.closest_point(&p1), p1);

        // 点在盒外
        let p2 = Point3::new(2.0, 0.5, 0.5);
        assert_eq!(bbox.closest_point(&p2), Point3::new(1.0, 0.5, 0.5));

        let p3 = Point3::new(-1.0, 0.5, 0.5);
        assert_eq!(bbox.closest_point(&p3), Point3::new(0.0, 0.5, 0.5));
    }

    #[test]
    fn test_box3_distance_to_point() {
        let bbox = Box3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 1.0));

        // 点在盒内
        let p1 = Point3::new(0.5, 0.5, 0.5);
        assert_relative_eq!(bbox.distance_to_point(&p1), 0.0);

        // 点在盒外
        let p2 = Point3::new(2.0, 0.0, 0.0);
        assert_relative_eq!(bbox.distance_to_point(&p2), 1.0);
    }
}
