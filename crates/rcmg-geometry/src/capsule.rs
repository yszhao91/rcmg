//! 三维胶囊体

use rcmg_core::XYZ;

/// 三维胶囊体（两端半球 + 中间圆柱）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    /// 起点（下端球心）
    pub point_a: XYZ<f32>,
    /// 终点（上端球心）
    pub point_b: XYZ<f32>,
    /// 半径
    pub radius: f32,
}

impl Capsule {
    /// 创建胶囊体
    pub fn new(point_a: XYZ<f32>, point_b: XYZ<f32>, radius: f32) -> Self {
        Self {
            point_a,
            point_b,
            radius,
        }
    }

    /// 创建单位胶囊体（沿 Y 轴，半径 0.5，高度 2.0）
    pub fn unit() -> Self {
        Self::new(XYZ::new(0.0, -1.0, 0.0), XYZ::new(0.0, 1.0, 0.0), 0.5)
    }

    /// 创建垂直胶囊体（沿 Y 轴）
    pub fn vertical(center: XYZ<f32>, half_height: f32, radius: f32) -> Self {
        Self::new(
            center - XYZ::new(0.0, half_height, 0.0),
            center + XYZ::new(0.0, half_height, 0.0),
            radius,
        )
    }

    /// 获取中心点
    pub fn center(&self) -> XYZ<f32> {
        (self.point_a + self.point_b) * 0.5
    }

    /// 获取轴向量（从 A 到 B）
    pub fn axis(&self) -> XYZ<f32> {
        self.point_b - self.point_a
    }

    /// 获取圆柱段高度
    pub fn cylinder_height(&self) -> f32 {
        (self.point_b - self.point_a).length()
    }

    /// 获取总高度（包括两端半球）
    pub fn total_height(&self) -> f32 {
        self.cylinder_height() + 2.0 * self.radius
    }

    /// 计算体积
    pub fn volume(&self) -> f32 {
        let cylinder_height = self.cylinder_height();
        let cylinder_volume = core::f32::consts::PI * self.radius * self.radius * cylinder_height;
        let sphere_volume = (4.0 / 3.0) * core::f32::consts::PI * self.radius.powi(3);
        cylinder_volume + sphere_volume
    }

    /// 计算表面积
    pub fn surface_area(&self) -> f32 {
        let cylinder_height = self.cylinder_height();
        let cylinder_area = 2.0 * core::f32::consts::PI * self.radius * cylinder_height;
        let sphere_area = 4.0 * core::f32::consts::PI * self.radius * self.radius;
        cylinder_area + sphere_area
    }

    /// 判断点是否在胶囊体内
    pub fn contains(&self, point: XYZ<f32>) -> bool {
        self.signed_distance(point) <= 0.0
    }

    /// 到胶囊表面的有向距离（内负外正）；零长轴按球体处理。
    pub fn signed_distance(&self, point: XYZ<f32>) -> f32 {
        crate::distance::point_to_segment(point, self.point_a, self.point_b) - self.radius
    }

    /// 获取轴线段上最近点；复用公共线段核，不折叠非零短轴。
    pub fn closest_point_on_segment(&self, point: XYZ<f32>) -> XYZ<f32> {
        use crate::projection::{narrow, wide};
        let point = wide(point);
        narrow(
            crate::segment_pair::closest_segment_pair(
                wide(self.point_a),
                wide(self.point_b),
                point,
                point,
            )
            .points[0],
        )
    }

    /// 获取胶囊表面最近点；轴上非唯一解必须垂直于真实轴，零长退化为球。
    pub fn closest_point_on_surface(&self, point: XYZ<f32>) -> XYZ<f32> {
        use crate::projection::{narrow, radial_direction, unit_or, wide};
        let point = wide(point);
        let a = wide(self.point_a);
        let b = wide(self.point_b);
        let center = crate::segment_pair::closest_segment_pair(a, b, point, point).points[0];
        let direction = unit_or(point - center, radial_direction(b - a));
        narrow(center + direction * f64::from(self.radius))
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> (XYZ<f32>, XYZ<f32>) {
        let min_x = self.point_a.x.min(self.point_b.x) - self.radius;
        let min_y = self.point_a.y.min(self.point_b.y) - self.radius;
        let min_z = self.point_a.z.min(self.point_b.z) - self.radius;

        let max_x = self.point_a.x.max(self.point_b.x) + self.radius;
        let max_y = self.point_a.y.max(self.point_b.y) + self.radius;
        let max_z = self.point_a.z.max(self.point_b.z) + self.radius;

        (XYZ::new(min_x, min_y, min_z), XYZ::new(max_x, max_y, max_z))
    }

    /// 平移胶囊体
    pub fn translate(&self, offset: XYZ<f32>) -> Self {
        Self::new(self.point_a + offset, self.point_b + offset, self.radius)
    }

    /// 缩放胶囊体
    pub fn scale(&self, factor: f32) -> Self {
        let center = self.center();
        Self::new(
            center + (self.point_a - center) * factor,
            center + (self.point_b - center) * factor,
            self.radius * factor,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capsule_creation() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 0.5);
        assert_eq!(capsule.point_a, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(capsule.point_b, XYZ::new(0.0, 2.0, 0.0));
        assert_eq!(capsule.radius, 0.5);
    }

    #[test]
    fn test_unit_capsule() {
        let capsule = Capsule::unit();
        assert_eq!(capsule.radius, 0.5);
        assert!((capsule.cylinder_height() - 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_vertical_capsule() {
        let capsule = Capsule::vertical(XYZ::new(1.0, 2.0, 3.0), 1.0, 0.5);
        assert_eq!(capsule.point_a, XYZ::new(1.0, 1.0, 3.0));
        assert_eq!(capsule.point_b, XYZ::new(1.0, 3.0, 3.0));
    }

    #[test]
    fn test_center() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 4.0, 0.0), 0.5);
        let center = capsule.center();
        assert_eq!(center, XYZ::new(0.0, 2.0, 0.0));
    }

    #[test]
    fn test_cylinder_height() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 3.0, 0.0), 0.5);
        assert!((capsule.cylinder_height() - 3.0).abs() < 1e-5);
    }

    #[test]
    fn test_total_height() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 0.5);
        assert!((capsule.total_height() - 3.0).abs() < 1e-5);
    }

    #[test]
    fn test_volume() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 1.0);
        let cylinder_vol = core::f32::consts::PI * 1.0 * 1.0 * 2.0;
        let sphere_vol = (4.0 / 3.0) * core::f32::consts::PI * 1.0;
        let expected = cylinder_vol + sphere_vol;
        assert!((capsule.volume() - expected).abs() < 1e-4);
    }

    #[test]
    fn test_surface_area() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 1.0);
        let cylinder_area = 2.0 * core::f32::consts::PI * 1.0 * 2.0;
        let sphere_area = 4.0 * core::f32::consts::PI * 1.0 * 1.0;
        let expected = cylinder_area + sphere_area;
        assert!((capsule.surface_area() - expected).abs() < 1e-4);
    }

    #[test]
    fn test_contains() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 0.5);

        // 中心轴上
        assert!(capsule.contains(XYZ::new(0.0, 1.0, 0.0)));

        // 圆柱段内
        assert!(capsule.contains(XYZ::new(0.3, 1.0, 0.0)));

        // 下端半球内
        assert!(capsule.contains(XYZ::new(0.3, -0.3, 0.0)));

        // 外部
        assert!(!capsule.contains(XYZ::new(1.0, 1.0, 0.0)));
    }

    #[test]
    fn test_signed_distance() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 0.5);

        // 中心轴上
        let dist = capsule.signed_distance(XYZ::new(0.0, 1.0, 0.0));
        assert!((dist + 0.5).abs() < 1e-5);

        // 表面上
        let dist = capsule.signed_distance(XYZ::new(0.5, 1.0, 0.0));
        assert!(dist.abs() < 1e-5);

        // 外部
        let dist = capsule.signed_distance(XYZ::new(1.0, 1.0, 0.0));
        assert!(dist > 0.0);
    }

    #[test]
    fn test_closest_point_on_segment() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 0.5);

        // 中间点
        let closest = capsule.closest_point_on_segment(XYZ::new(1.0, 1.0, 0.0));
        assert_eq!(closest, XYZ::new(0.0, 1.0, 0.0));

        // 超出上端
        let closest = capsule.closest_point_on_segment(XYZ::new(0.0, 5.0, 0.0));
        assert_eq!(closest, XYZ::new(0.0, 2.0, 0.0));

        // 超出下端
        let closest = capsule.closest_point_on_segment(XYZ::new(0.0, -5.0, 0.0));
        assert_eq!(closest, XYZ::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_bounding_box() {
        let capsule = Capsule::new(XYZ::new(1.0, 2.0, 3.0), XYZ::new(1.0, 5.0, 3.0), 0.5);
        let (min, max) = capsule.bounding_box();
        assert_eq!(min, XYZ::new(0.5, 1.5, 2.5));
        assert_eq!(max, XYZ::new(1.5, 5.5, 3.5));
    }

    #[test]
    fn test_translate() {
        let capsule = Capsule::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 0.5);
        let translated = capsule.translate(XYZ::new(5.0, 6.0, 7.0));
        assert_eq!(translated.point_a, XYZ::new(5.0, 6.0, 7.0));
        assert_eq!(translated.point_b, XYZ::new(5.0, 8.0, 7.0));
    }

    #[test]
    fn test_scale() {
        let capsule = Capsule::new(XYZ::new(0.0, -1.0, 0.0), XYZ::new(0.0, 1.0, 0.0), 0.5);
        let scaled = capsule.scale(2.0);
        assert_eq!(scaled.point_a, XYZ::new(0.0, -2.0, 0.0));
        assert_eq!(scaled.point_b, XYZ::new(0.0, 2.0, 0.0));
        assert_eq!(scaled.radius, 1.0);
    }
}
