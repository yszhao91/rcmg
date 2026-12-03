//! 三维圆环

use rcmg_core::XYZ;

/// 三维圆环
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Torus {
    /// 圆环中心
    pub center: XYZ<f32>,
    /// 大半径（从中心到管道中心的距离）
    pub major_radius: f32,
    /// 小半径（管道半径）
    pub minor_radius: f32,
}

impl Torus {
    /// 创建圆环
    pub fn new(center: XYZ<f32>, major_radius: f32, minor_radius: f32) -> Self {
        Self {
            center,
            major_radius,
            minor_radius,
        }
    }

    /// 创建单位圆环（中心在原点，大半径1，小半径0.25）
    pub fn unit() -> Self {
        Self::new(XYZ::ZERO, 1.0, 0.25)
    }

    /// 计算体积
    pub fn volume(&self) -> f32 {
        2.0 * core::f32::consts::PI
            * core::f32::consts::PI
            * self.major_radius
            * self.minor_radius
            * self.minor_radius
    }

    /// 计算表面积
    pub fn surface_area(&self) -> f32 {
        4.0 * core::f32::consts::PI * core::f32::consts::PI * self.major_radius * self.minor_radius
    }

    /// 判断点是否在圆环内
    pub fn contains(&self, point: XYZ<f32>) -> bool {
        let rel = point - self.center;

        // 计算到中心轴的距离
        let dist_to_axis = (rel.x * rel.x + rel.z * rel.z).sqrt();

        // 计算到管道中心的距离
        let dist_to_tube_center =
            ((dist_to_axis - self.major_radius).powi(2) + rel.y * rel.y).sqrt();

        dist_to_tube_center <= self.minor_radius
    }

    /// 计算点到圆环表面的有向距离（内部为负，外部为正）
    pub fn signed_distance(&self, point: XYZ<f32>) -> f32 {
        let rel = point - self.center;

        // 计算到中心轴的距离
        let dist_to_axis = (rel.x * rel.x + rel.z * rel.z).sqrt();

        // 计算到管道中心的距离
        let dist_to_tube_center =
            ((dist_to_axis - self.major_radius).powi(2) + rel.y * rel.y).sqrt();

        dist_to_tube_center - self.minor_radius
    }

    /// 获取圆环表面上的点（参数化）
    /// - `u`: 大圆角度 [0, 2π]
    /// - `v`: 小圆角度 [0, 2π]
    pub fn point_at(&self, u: f32, v: f32) -> XYZ<f32> {
        let cos_u = u.cos();
        let sin_u = u.sin();
        let cos_v = v.cos();
        let sin_v = v.sin();

        let r = self.major_radius + self.minor_radius * cos_v;

        self.center + XYZ::new(r * cos_u, self.minor_radius * sin_v, r * sin_u)
    }

    /// 获取圆环表面的法线（参数化）
    pub fn normal_at(&self, u: f32, v: f32) -> XYZ<f32> {
        let cos_u = u.cos();
        let sin_u = u.sin();
        let cos_v = v.cos();
        let sin_v = v.sin();

        XYZ::new(cos_v * cos_u, sin_v, cos_v * sin_u).normalize()
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> (XYZ<f32>, XYZ<f32>) {
        let outer_radius = self.major_radius + self.minor_radius;

        let min = self.center - XYZ::new(outer_radius, self.minor_radius, outer_radius);
        let max = self.center + XYZ::new(outer_radius, self.minor_radius, outer_radius);

        (min, max)
    }

    /// 平移圆环
    pub fn translate(&self, offset: XYZ<f32>) -> Self {
        Self::new(self.center + offset, self.major_radius, self.minor_radius)
    }

    /// 缩放圆环
    pub fn scale(&self, factor: f32) -> Self {
        Self::new(
            self.center,
            self.major_radius * factor,
            self.minor_radius * factor,
        )
    }

    /// 判断是否为自相交圆环（小半径大于大半径）
    pub fn is_self_intersecting(&self) -> bool {
        self.minor_radius > self.major_radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_torus_creation() {
        let torus = Torus::new(XYZ::new(1.0, 2.0, 3.0), 2.0, 0.5);
        assert_eq!(torus.center, XYZ::new(1.0, 2.0, 3.0));
        assert_eq!(torus.major_radius, 2.0);
        assert_eq!(torus.minor_radius, 0.5);
    }

    #[test]
    fn test_unit_torus() {
        let torus = Torus::unit();
        assert_eq!(torus.center, XYZ::ZERO);
        assert_eq!(torus.major_radius, 1.0);
        assert_eq!(torus.minor_radius, 0.25);
    }

    #[test]
    fn test_volume() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 1.0);
        let volume = torus.volume();
        let expected = 2.0 * core::f32::consts::PI * core::f32::consts::PI * 2.0 * 1.0 * 1.0;
        assert!((volume - expected).abs() < 1e-4);
    }

    #[test]
    fn test_surface_area() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 1.0);
        let area = torus.surface_area();
        let expected = 4.0 * core::f32::consts::PI * core::f32::consts::PI * 2.0 * 1.0;
        assert!((area - expected).abs() < 1e-4);
    }

    #[test]
    fn test_contains() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 0.5);

        // 管道中心点
        assert!(torus.contains(XYZ::new(2.0, 0.0, 0.0)));

        // 管道内部
        assert!(torus.contains(XYZ::new(2.3, 0.0, 0.0)));

        // 管道外部
        assert!(!torus.contains(XYZ::new(3.0, 0.0, 0.0)));

        // 中心孔内
        assert!(!torus.contains(XYZ::new(0.0, 0.0, 0.0)));
    }

    #[test]
    fn test_signed_distance() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 0.5);

        // 管道中心点
        let dist = torus.signed_distance(XYZ::new(2.0, 0.0, 0.0));
        assert!((dist + 0.5).abs() < 1e-5);

        // 管道表面
        let dist = torus.signed_distance(XYZ::new(2.5, 0.0, 0.0));
        assert!(dist.abs() < 1e-5);

        // 管道外部
        let dist = torus.signed_distance(XYZ::new(3.0, 0.0, 0.0));
        assert!(dist > 0.0);
    }

    #[test]
    fn test_point_at() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 0.5);

        // u=0, v=0: 外侧最远点
        let p = torus.point_at(0.0, 0.0);
        assert!((p.x - 2.5).abs() < 1e-5);
        assert!(p.y.abs() < 1e-5);
        assert!(p.z.abs() < 1e-5);

        // u=0, v=π: 内侧最近点
        let p = torus.point_at(0.0, core::f32::consts::PI);
        assert!((p.x - 1.5).abs() < 1e-5);
        assert!(p.y.abs() < 1e-5);
        assert!(p.z.abs() < 1e-5);
    }

    #[test]
    fn test_normal_at() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 0.5);

        // u=0, v=0: 法线指向外
        let n = torus.normal_at(0.0, 0.0);
        assert!((n.x - 1.0).abs() < 1e-5);
        assert!(n.y.abs() < 1e-5);
        assert!(n.z.abs() < 1e-5);
    }

    #[test]
    fn test_bounding_box() {
        let torus = Torus::new(XYZ::new(1.0, 2.0, 3.0), 2.0, 0.5);
        let (min, max) = torus.bounding_box();
        assert_eq!(min, XYZ::new(-1.5, 1.5, 0.5));
        assert_eq!(max, XYZ::new(3.5, 2.5, 5.5));
    }

    #[test]
    fn test_translate() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 0.5);
        let translated = torus.translate(XYZ::new(5.0, 6.0, 7.0));
        assert_eq!(translated.center, XYZ::new(5.0, 6.0, 7.0));
        assert_eq!(translated.major_radius, 2.0);
        assert_eq!(translated.minor_radius, 0.5);
    }

    #[test]
    fn test_scale() {
        let torus = Torus::new(XYZ::ZERO, 2.0, 0.5);
        let scaled = torus.scale(2.0);
        assert_eq!(scaled.major_radius, 4.0);
        assert_eq!(scaled.minor_radius, 1.0);
    }

    #[test]
    fn test_is_self_intersecting() {
        let normal_torus = Torus::new(XYZ::ZERO, 2.0, 0.5);
        assert!(!normal_torus.is_self_intersecting());

        let self_intersecting = Torus::new(XYZ::ZERO, 1.0, 2.0);
        assert!(self_intersecting.is_self_intersecting());
    }
}
