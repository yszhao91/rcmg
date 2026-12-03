//! 轴对齐包围盒（AABB）
//!
//! AABB 是最简单的包围体，由最小点和最大点定义。

use rcmg_core::XYZ;

/// 轴对齐包围盒（3D）
///
/// # 示例
///
/// ```
/// use rcmg_geometry::AABB;
/// use rcmg_core::XYZ;
///
/// let aabb = AABB::from_min_max(
///     XYZ::new(-1.0, -1.0, -1.0),
///     XYZ::new(1.0, 1.0, 1.0),
/// );
///
/// assert!(aabb.contains_point(XYZ::ZERO));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct AABB {
    /// 最小点
    pub min: XYZ<f32>,
    /// 最大点
    pub max: XYZ<f32>,
}

impl AABB {
    /// 空包围盒（反向无穷）
    pub const EMPTY: Self = Self {
        min: XYZ::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
        max: XYZ::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
    };

    /// 从最小点和最大点创建 AABB
    #[inline]
    pub fn from_min_max(min: XYZ<f32>, max: XYZ<f32>) -> Self {
        Self { min, max }
    }

    /// 从最小点和最大点创建 AABB（`from_min_max` 的别名，向后兼容）
    #[inline]
    pub fn new(min: XYZ<f32>, max: XYZ<f32>) -> Self {
        Self::from_min_max(min, max)
    }

    /// 从中心点和半尺寸创建 AABB
    #[inline]
    pub fn from_center_half_extents(center: XYZ<f32>, half_extents: XYZ<f32>) -> Self {
        Self {
            min: center - half_extents,
            max: center + half_extents,
        }
    }

    /// 从点集创建 AABB
    pub fn from_points(points: &[XYZ<f32>]) -> Self {
        if points.is_empty() {
            return Self::EMPTY;
        }

        let mut min = points[0];
        let mut max = points[0];

        for &point in &points[1..] {
            min = XYZ::new(min.x.min(point.x), min.y.min(point.y), min.z.min(point.z));
            max = XYZ::new(max.x.max(point.x), max.y.max(point.y), max.z.max(point.z));
        }

        Self { min, max }
    }

    /// 获取中心点
    #[inline]
    pub fn center(&self) -> XYZ<f32> {
        (self.min + self.max) * 0.5
    }

    /// 获取半尺寸
    #[inline]
    pub fn half_extents(&self) -> XYZ<f32> {
        (self.max - self.min) * 0.5
    }

    /// 获取尺寸
    #[inline]
    pub fn size(&self) -> XYZ<f32> {
        self.max - self.min
    }

    /// 计算体积
    #[inline]
    pub fn volume(&self) -> f32 {
        let size = self.size();
        size.x * size.y * size.z
    }

    /// 计算表面积
    #[inline]
    pub fn surface_area(&self) -> f32 {
        let size = self.size();
        2.0 * (size.x * size.y + size.y * size.z + size.z * size.x)
    }

    /// 判断点是否在 AABB 内
    #[inline]
    pub fn contains_point(&self, point: XYZ<f32>) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    /// 判断是否包含另一个 AABB
    #[inline]
    pub fn contains_aabb(&self, other: &AABB) -> bool {
        self.min.x <= other.min.x
            && self.max.x >= other.max.x
            && self.min.y <= other.min.y
            && self.max.y >= other.max.y
            && self.min.z <= other.min.z
            && self.max.z >= other.max.z
    }

    /// 判断两个 AABB 是否相交
    #[inline]
    pub fn intersects(&self, other: &AABB) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }

    /// 计算相交部分
    #[inline]
    pub fn intersection(&self, other: &AABB) -> Option<AABB> {
        if !self.intersects(other) {
            return None;
        }
        Some(AABB {
            min: XYZ::new(
                self.min.x.max(other.min.x),
                self.min.y.max(other.min.y),
                self.min.z.max(other.min.z),
            ),
            max: XYZ::new(
                self.max.x.min(other.max.x),
                self.max.y.min(other.max.y),
                self.max.z.min(other.max.z),
            ),
        })
    }

    /// 合并两个 AABB
    #[inline]
    pub fn union(&self, other: &AABB) -> AABB {
        AABB {
            min: XYZ::new(
                self.min.x.min(other.min.x),
                self.min.y.min(other.min.y),
                self.min.z.min(other.min.z),
            ),
            max: XYZ::new(
                self.max.x.max(other.max.x),
                self.max.y.max(other.max.y),
                self.max.z.max(other.max.z),
            ),
        }
    }

    /// 合并两个 AABB（`union` 的别名，向后兼容）
    #[inline]
    pub fn merge(&self, other: &AABB) -> AABB {
        self.union(other)
    }

    /// 扩展以包含点
    #[inline]
    pub fn expand_to_include(&mut self, point: XYZ<f32>) {
        self.min = XYZ::new(
            self.min.x.min(point.x),
            self.min.y.min(point.y),
            self.min.z.min(point.z),
        );
        self.max = XYZ::new(
            self.max.x.max(point.x),
            self.max.y.max(point.y),
            self.max.z.max(point.z),
        );
    }

    /// 扩展以包含 AABB
    #[inline]
    pub fn expand_to_include_aabb(&mut self, other: &AABB) {
        self.min = XYZ::new(
            self.min.x.min(other.min.x),
            self.min.y.min(other.min.y),
            self.min.z.min(other.min.z),
        );
        self.max = XYZ::new(
            self.max.x.max(other.max.x),
            self.max.y.max(other.max.y),
            self.max.z.max(other.max.z),
        );
    }

    /// 扩展指定距离
    #[inline]
    pub fn expand(&self, amount: f32) -> AABB {
        let expansion = XYZ::new(amount, amount, amount);
        AABB {
            min: self.min - expansion,
            max: self.max + expansion,
        }
    }

    /// 计算最近点
    #[inline]
    pub fn closest_point(&self, point: XYZ<f32>) -> XYZ<f32> {
        XYZ::new(
            point.x.clamp(self.min.x, self.max.x),
            point.y.clamp(self.min.y, self.max.y),
            point.z.clamp(self.min.z, self.max.z),
        )
    }

    /// 计算点到 AABB 的距离平方
    #[inline]
    pub fn distance_squared(&self, point: XYZ<f32>) -> f32 {
        let closest = self.closest_point(point);
        (closest - point).length_squared()
    }

    /// 计算点到 AABB 的距离
    #[inline]
    pub fn distance(&self, point: XYZ<f32>) -> f32 {
        self.distance_squared(point).sqrt()
    }

    /// 射线与 AABB 相交测试
    ///
    /// 返回相交的 t 值（如果相交）
    pub fn intersect_ray(&self, origin: XYZ<f32>, direction: XYZ<f32>) -> Option<f32> {
        let inv_dir = XYZ::new(1.0 / direction.x, 1.0 / direction.y, 1.0 / direction.z);

        let t1 = (self.min.x - origin.x) * inv_dir.x;
        let t2 = (self.max.x - origin.x) * inv_dir.x;
        let t3 = (self.min.y - origin.y) * inv_dir.y;
        let t4 = (self.max.y - origin.y) * inv_dir.y;
        let t5 = (self.min.z - origin.z) * inv_dir.z;
        let t6 = (self.max.z - origin.z) * inv_dir.z;

        let tmin = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
        let tmax = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));

        if tmax < 0.0 || tmin > tmax {
            None
        } else {
            Some(if tmin < 0.0 { tmax } else { tmin })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_min_max() {
        let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
        assert_eq!(aabb.min, XYZ::new(-1.0, -1.0, -1.0));
        assert_eq!(aabb.max, XYZ::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_from_center_half_extents() {
        let aabb = AABB::from_center_half_extents(XYZ::ZERO, XYZ::new(1.0, 1.0, 1.0));
        assert_eq!(aabb.min, XYZ::new(-1.0, -1.0, -1.0));
        assert_eq!(aabb.max, XYZ::new(1.0, 1.0, 1.0));
    }

    #[test]
    fn test_from_points() {
        let points = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(-1.0, -2.0, -3.0),
        ];

        let aabb = AABB::from_points(&points);
        assert_eq!(aabb.min, XYZ::new(-1.0, -2.0, -3.0));
        assert_eq!(aabb.max, XYZ::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_center() {
        let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
        assert_eq!(aabb.center(), XYZ::ZERO);
    }

    #[test]
    fn test_contains_point() {
        let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
        assert!(aabb.contains_point(XYZ::ZERO));
        assert!(aabb.contains_point(XYZ::new(0.5, 0.5, 0.5)));
        assert!(!aabb.contains_point(XYZ::new(2.0, 0.0, 0.0)));
    }

    #[test]
    fn test_intersects() {
        let aabb1 = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
        let aabb2 = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));
        let aabb3 = AABB::from_min_max(XYZ::new(2.0, 2.0, 2.0), XYZ::new(3.0, 3.0, 3.0));

        assert!(aabb1.intersects(&aabb2));
        assert!(!aabb1.intersects(&aabb3));
    }

    #[test]
    fn test_union() {
        let aabb1 = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
        let aabb2 = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));

        let union = aabb1.union(&aabb2);
        assert_eq!(union.min, XYZ::new(-1.0, -1.0, -1.0));
        assert_eq!(union.max, XYZ::new(2.0, 2.0, 2.0));
    }

    #[test]
    fn test_volume() {
        let aabb = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 3.0, 4.0));
        assert_eq!(aabb.volume(), 24.0);
    }

    #[test]
    fn test_closest_point() {
        let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
        assert_eq!(aabb.closest_point(XYZ::ZERO), XYZ::ZERO);
        assert_eq!(
            aabb.closest_point(XYZ::new(2.0, 2.0, 2.0)),
            XYZ::new(1.0, 1.0, 1.0)
        );
        assert_eq!(
            aabb.closest_point(XYZ::new(-2.0, -2.0, -2.0)),
            XYZ::new(-1.0, -1.0, -1.0)
        );
    }

    #[test]
    fn test_intersect_ray() {
        let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));

        let ray_origin = XYZ::new(-5.0, 0.0, 0.0);
        let ray_dir = XYZ::new(1.0, 0.0, 0.0);

        let t = aabb.intersect_ray(ray_origin, ray_dir);
        assert!(t.is_some());
        assert!((t.unwrap() - 4.0).abs() < 1e-5);
    }
}
