//! 射线（Ray）
//!
//! 射线由一个起点和一个方向定义，用于相交测试和光线追踪。

use rcmg_core::XYZ;

/// 三维射线
///
/// # 示例
///
/// ```
/// use rcmg_geometry::Ray;
/// use rcmg_core::XYZ;
///
/// let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
/// let point = ray.point_at(2.0);
/// assert_eq!(point, XYZ::new(2.0, 0.0, 0.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Ray {
    /// 射线起点
    pub origin: XYZ<f32>,
    /// 射线方向（单位向量）
    pub direction: XYZ<f32>,
}

impl Ray {
    /// 创建新射线
    #[inline]
    pub fn new(origin: XYZ<f32>, direction: XYZ<f32>) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }

    /// 从两点创建射线
    #[inline]
    pub fn from_points(start: XYZ<f32>, end: XYZ<f32>) -> Self {
        Self::new(start, end - start)
    }

    /// 获取射线上参数为 t 的点
    #[inline]
    pub fn point_at(&self, t: f32) -> XYZ<f32> {
        self.origin + self.direction * t
    }

    /// 计算点到射线的距离
    pub fn distance_to_point(&self, point: XYZ<f32>) -> f32 {
        let v = point - self.origin;
        let proj = v.dot(self.direction);

        if proj < 0.0 {
            // 点在射线起点之前
            v.length()
        } else {
            // 点在射线上或旁边
            let closest = self.origin + self.direction * proj;
            (point - closest).length()
        }
    }

    /// 计算点在射线上的投影点
    pub fn project_point(&self, point: XYZ<f32>) -> XYZ<f32> {
        let v = point - self.origin;
        let t = v.dot(self.direction).max(0.0);
        self.point_at(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_creation() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(2.0, 0.0, 0.0));
        assert_eq!(ray.origin, XYZ::ZERO);
        assert_eq!(ray.direction, XYZ::new(1.0, 0.0, 0.0)); // 归一化
    }

    #[test]
    fn test_from_points() {
        let ray = Ray::from_points(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(ray.origin, XYZ::ZERO);
        assert_eq!(ray.direction, XYZ::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_point_at() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(ray.point_at(2.0), XYZ::new(2.0, 0.0, 0.0));
    }

    #[test]
    fn test_distance_to_point() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));

        // 点在射线旁边
        let point = XYZ::new(1.0, 3.0, 0.0);
        let distance = ray.distance_to_point(point);
        assert!((distance - 3.0).abs() < 1e-6);

        // 点在射线起点之前
        let point = XYZ::new(-1.0, 0.0, 0.0);
        let distance = ray.distance_to_point(point);
        assert!((distance - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_project_point() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));

        let point = XYZ::new(2.0, 3.0, 0.0);
        let projected = ray.project_point(point);
        assert_eq!(projected, XYZ::new(2.0, 0.0, 0.0));

        // 点在射线起点之前，投影到起点
        let point = XYZ::new(-1.0, 3.0, 0.0);
        let projected = ray.project_point(point);
        assert_eq!(projected, XYZ::ZERO);
    }

    // ========== 边界条件测试 ==========

    #[test]
    fn test_ray_point_at_zero() {
        let ray = Ray::new(XYZ::new(1.0, 2.0, 3.0), XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(ray.point_at(0.0), ray.origin);
    }

    #[test]
    fn test_ray_point_at_negative() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(ray.point_at(-2.0), XYZ::new(-2.0, 0.0, 0.0));
    }

    #[test]
    fn test_distance_to_point_on_ray() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
        let point = XYZ::new(5.0, 0.0, 0.0);
        assert!(ray.distance_to_point(point) < 1e-6);
    }

    #[test]
    fn test_distance_to_point_at_origin() {
        let ray = Ray::new(XYZ::new(1.0, 2.0, 3.0), XYZ::new(1.0, 0.0, 0.0));
        assert!(ray.distance_to_point(ray.origin) < 1e-6);
    }

    #[test]
    fn test_project_point_on_ray() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
        let point = XYZ::new(5.0, 0.0, 0.0);
        assert_eq!(ray.project_point(point), point);
    }

    #[test]
    fn test_project_point_at_origin() {
        let ray = Ray::new(XYZ::new(1.0, 2.0, 3.0), XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(ray.project_point(ray.origin), ray.origin);
    }

    #[test]
    fn test_from_points_same_point() {
        // 两点相同时，方向向量为零，归一化会产生 NaN
        let ray = Ray::from_points(XYZ::new(1.0, 2.0, 3.0), XYZ::new(1.0, 2.0, 3.0));
        // 验证方向向量包含 NaN（这是预期行为，调用者应避免传入相同点）
        assert!(ray.direction.x.is_nan() || ray.direction.y.is_nan() || ray.direction.z.is_nan());
    }

    #[test]
    fn test_ray_direction_normalization() {
        let ray = Ray::new(XYZ::ZERO, XYZ::new(3.0, 4.0, 0.0));
        assert!((ray.direction.length() - 1.0).abs() < 1e-6);
        assert!((ray.direction.x - 0.6).abs() < 1e-6);
        assert!((ray.direction.y - 0.8).abs() < 1e-6);
    }
}
