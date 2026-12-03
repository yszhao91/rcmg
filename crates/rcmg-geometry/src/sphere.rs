//! 球体类型

use crate::Point3;
use rcmg_core::{FloatScalar, Vec3};

/// 三维球体
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere<T = f32> {
    /// 球心
    pub center: Point3<T>,
    /// 半径
    pub radius: T,
}

impl<T: FloatScalar> Sphere<T> {
    /// 创建新球体
    #[inline]
    pub fn new(center: Point3<T>, radius: T) -> Self {
        Self { center, radius }
    }

    /// 创建单位球（原点，半径1）
    #[inline]
    pub fn unit() -> Self {
        Self {
            center: Point3::origin(),
            radius: T::one(),
        }
    }

    /// 计算表面积
    #[inline]
    pub fn surface_area(&self) -> T {
        T::from_f32(4.0) * T::from_f32(core::f32::consts::PI) * self.radius * self.radius
    }

    /// 计算体积
    #[inline]
    pub fn volume(&self) -> T {
        T::from_f32(4.0 / 3.0)
            * T::from_f32(core::f32::consts::PI)
            * self.radius
            * self.radius
            * self.radius
    }

    /// 判断点是否在球内
    #[inline]
    pub fn contains(&self, point: &Point3<T>) -> bool {
        self.center.distance_squared(point) <= self.radius * self.radius
    }

    /// 判断点是否在球面上（带容差）
    #[inline]
    pub fn on_surface(&self, point: &Point3<T>, epsilon: T) -> bool {
        let dist_sq = self.center.distance_squared(point);
        let r_sq = self.radius * self.radius;
        (dist_sq - r_sq).abs() <= epsilon * epsilon
    }

    /// 计算点到球面的最短距离（负值表示在球内）
    #[inline]
    pub fn distance_to_surface(&self, point: &Point3<T>) -> T {
        self.center.distance(point) - self.radius
    }

    /// 计算点在球面上的最近点
    #[inline]
    pub fn closest_point(&self, point: &Point3<T>) -> Point3<T> {
        let dir = (*point - self.center).normalize();
        self.center + dir * self.radius
    }

    /// 平移球体
    #[inline]
    pub fn translate(&self, offset: Vec3<T>) -> Self {
        Self {
            center: self.center + offset,
            radius: self.radius,
        }
    }

    /// 缩放球体
    #[inline]
    pub fn scale(&self, factor: T) -> Self {
        Self {
            center: self.center,
            radius: self.radius * factor,
        }
    }

    /// 判断两个球体是否相交
    #[inline]
    pub fn intersects(&self, other: &Sphere<T>) -> bool {
        let dist_sq = self.center.distance_squared(&other.center);
        let r_sum = self.radius + other.radius;
        dist_sq <= r_sum * r_sum
    }

    /// 判断一个球体是否完全包含另一个球体
    #[inline]
    pub fn contains_sphere(&self, other: &Sphere<T>) -> bool {
        let dist = self.center.distance(&other.center);
        dist + other.radius <= self.radius
    }

    /// 计算包围给定点集的最小球体（使用 Welzl 算法的简化版本）
    pub fn bounding_sphere(points: &[Point3<T>]) -> Option<Self> {
        if points.is_empty() {
            return None;
        }

        if points.len() == 1 {
            return Some(Self::new(points[0], T::zero()));
        }

        // 简化实现：使用 AABB 的中心和最远点
        let mut min = points[0];
        let mut max = points[0];

        for &p in points.iter().skip(1) {
            min = Point3::new(min.x().min(p.x()), min.y().min(p.y()), min.z().min(p.z()));
            max = Point3::new(max.x().max(p.x()), max.y().max(p.y()), max.z().max(p.z()));
        }

        let center = min.midpoint(&max);
        let mut radius = T::ZERO;

        for &p in points {
            let dist = center.distance(&p);
            if dist > radius {
                radius = dist;
            }
        }

        Some(Self::new(center, radius))
    }

    /// 计算两个球体的并集球体（最小包围球）
    pub fn union(&self, other: &Sphere<T>) -> Self {
        let dist = self.center.distance(&other.center);

        // 如果一个球包含另一个，返回较大的球
        if dist + other.radius <= self.radius {
            return *self;
        }
        if dist + self.radius <= other.radius {
            return *other;
        }

        // 计算新的半径和中心
        let new_radius = (dist + self.radius + other.radius) * T::from_f32(0.5);
        let dir = (other.center - self.center).normalize();
        let new_center = self.center + dir * (new_radius - self.radius);

        Self::new(new_center, new_radius)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sphere_creation() {
        let sphere = Sphere::new(Point3::new(1.0, 2.0, 3.0), 5.0);
        assert_eq!(sphere.center, Point3::new(1.0, 2.0, 3.0));
        assert_eq!(sphere.radius, 5.0);

        let unit = Sphere::<f32>::unit();
        assert_eq!(unit.center, Point3::origin());
        assert_eq!(unit.radius, 1.0);
    }

    #[test]
    fn test_sphere_surface_area() {
        let sphere = Sphere::new(Point3::origin(), 2.0_f32);
        let area = sphere.surface_area();
        let expected = 4.0 * core::f32::consts::PI * 4.0;
        assert!((area - expected).abs() < 1e-5);
    }

    #[test]
    fn test_sphere_volume() {
        let sphere = Sphere::new(Point3::origin(), 3.0_f32);
        let volume = sphere.volume();
        let expected = 4.0 / 3.0 * core::f32::consts::PI * 27.0;
        assert!((volume - expected).abs() < 1e-4);
    }

    #[test]
    fn test_sphere_contains() {
        let sphere = Sphere::new(Point3::origin(), 5.0_f32);

        assert!(sphere.contains(&Point3::new(0.0, 0.0, 0.0)));
        assert!(sphere.contains(&Point3::new(3.0, 0.0, 0.0)));
        assert!(sphere.contains(&Point3::new(0.0, 4.0, 0.0)));
        assert!(!sphere.contains(&Point3::new(5.0, 5.0, 0.0)));
    }

    #[test]
    fn test_sphere_on_surface() {
        let sphere = Sphere::new(Point3::origin(), 5.0_f32);

        assert!(sphere.on_surface(&Point3::new(5.0, 0.0, 0.0), 1e-5));
        assert!(sphere.on_surface(&Point3::new(0.0, 5.0, 0.0), 1e-5));
        assert!(sphere.on_surface(&Point3::new(3.0, 4.0, 0.0), 1e-5));
        assert!(!sphere.on_surface(&Point3::new(3.0, 3.0, 0.0), 1e-5));
    }

    #[test]
    fn test_sphere_distance_to_surface() {
        let sphere = Sphere::new(Point3::origin(), 5.0_f32);

        let dist1 = sphere.distance_to_surface(&Point3::new(10.0, 0.0, 0.0));
        assert!((dist1 - 5.0).abs() < 1e-5);

        let dist2 = sphere.distance_to_surface(&Point3::new(3.0, 0.0, 0.0));
        assert!((dist2 + 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_sphere_closest_point() {
        let sphere = Sphere::new(Point3::origin(), 5.0_f32);

        let closest = sphere.closest_point(&Point3::new(10.0, 0.0, 0.0));
        assert!((closest.x() - 5.0).abs() < 1e-5);
        assert!(closest.y().abs() < 1e-5);
        assert!(closest.z().abs() < 1e-5);
    }

    #[test]
    fn test_sphere_translate() {
        let sphere = Sphere::new(Point3::new(1.0, 2.0, 3.0), 5.0);
        let translated = sphere.translate(Vec3::new(1.0, 1.0, 1.0));

        assert_eq!(translated.center, Point3::new(2.0, 3.0, 4.0));
        assert_eq!(translated.radius, 5.0);
    }

    #[test]
    fn test_sphere_scale() {
        let sphere = Sphere::new(Point3::new(1.0, 2.0, 3.0), 5.0);
        let scaled = sphere.scale(2.0);

        assert_eq!(scaled.center, Point3::new(1.0, 2.0, 3.0));
        assert_eq!(scaled.radius, 10.0);
    }

    #[test]
    fn test_sphere_intersects() {
        let sphere1 = Sphere::new(Point3::origin(), 5.0_f32);
        let sphere2 = Sphere::new(Point3::new(8.0, 0.0, 0.0), 5.0);
        let sphere3 = Sphere::new(Point3::new(20.0, 0.0, 0.0), 5.0);

        assert!(sphere1.intersects(&sphere2));
        assert!(!sphere1.intersects(&sphere3));
    }

    #[test]
    fn test_sphere_contains_sphere() {
        let big = Sphere::new(Point3::origin(), 10.0_f32);
        let small = Sphere::new(Point3::new(2.0, 0.0, 0.0), 3.0);
        let outside = Sphere::new(Point3::new(20.0, 0.0, 0.0), 5.0);

        assert!(big.contains_sphere(&small));
        assert!(!big.contains_sphere(&outside));
    }

    #[test]
    fn test_sphere_bounding_sphere() {
        let points = vec![
            Point3::new(0.0_f32, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 0.0, 1.0),
        ];

        let sphere = Sphere::bounding_sphere(&points).unwrap();

        for &p in &points {
            assert!(sphere.contains(&p));
        }
    }

    #[test]
    fn test_sphere_union() {
        let sphere1 = Sphere::new(Point3::origin(), 5.0_f32);
        let sphere2 = Sphere::new(Point3::new(10.0, 0.0, 0.0), 5.0);

        let union = sphere1.union(&sphere2);

        assert!(union.contains_sphere(&sphere1));
        assert!(union.contains_sphere(&sphere2));
    }
}
