//! 二维圆

use rcmg_core::XY;

/// 二维圆
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle2 {
    /// 圆心
    pub center: XY<f32>,
    /// 半径
    pub radius: f32,
}

impl Circle2 {
    /// 创建圆
    pub fn new(center: XY<f32>, radius: f32) -> Self {
        Self { center, radius }
    }

    /// 单位圆（原点，半径1）
    pub fn unit() -> Self {
        Self::new(XY::ZERO, 1.0)
    }

    /// 计算面积
    pub fn area(&self) -> f32 {
        core::f32::consts::PI * self.radius * self.radius
    }

    /// 计算周长
    pub fn circumference(&self) -> f32 {
        2.0 * core::f32::consts::PI * self.radius
    }

    /// 判断点是否在圆内
    pub fn contains(&self, point: XY<f32>) -> bool {
        (point - self.center).length_squared() <= self.radius * self.radius
    }

    /// 判断点是否在圆上（带容差）
    pub fn on_boundary(&self, point: XY<f32>, tolerance: f32) -> bool {
        let dist = (point - self.center).length();
        (dist - self.radius).abs() <= tolerance
    }

    /// 计算点到圆心的距离
    pub fn distance_to_center(&self, point: XY<f32>) -> f32 {
        (point - self.center).length()
    }

    /// 计算点到圆边界的有向距离（内部为负，外部为正）
    pub fn signed_distance(&self, point: XY<f32>) -> f32 {
        self.distance_to_center(point) - self.radius
    }

    /// 获取圆上的点（角度 theta，弧度制）
    pub fn point_at(&self, theta: f32) -> XY<f32> {
        self.center + XY::new(self.radius * theta.cos(), self.radius * theta.sin())
    }

    /// 获取圆上的切线方向（角度 theta）
    pub fn tangent_at(&self, theta: f32) -> XY<f32> {
        XY::new(-theta.sin(), theta.cos())
    }

    /// 获取圆上的法线方向（角度 theta，指向外）
    pub fn normal_at(&self, theta: f32) -> XY<f32> {
        XY::new(theta.cos(), theta.sin())
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> (XY<f32>, XY<f32>) {
        let min = self.center - XY::new(self.radius, self.radius);
        let max = self.center + XY::new(self.radius, self.radius);
        (min, max)
    }

    /// 平移圆
    pub fn translate(&self, offset: XY<f32>) -> Self {
        Self::new(self.center + offset, self.radius)
    }

    /// 缩放圆
    pub fn scale(&self, factor: f32) -> Self {
        Self::new(self.center, self.radius * factor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_creation() {
        let circle = Circle2::new(XY::new(1.0, 2.0), 3.0);
        assert_eq!(circle.center, XY::new(1.0, 2.0));
        assert_eq!(circle.radius, 3.0);
    }

    #[test]
    fn test_unit_circle() {
        let circle = Circle2::unit();
        assert_eq!(circle.center, XY::ZERO);
        assert_eq!(circle.radius, 1.0);
    }

    #[test]
    fn test_area() {
        let circle = Circle2::new(XY::ZERO, 2.0);
        let area = circle.area();
        assert!((area - 4.0 * core::f32::consts::PI).abs() < 1e-5);
    }

    #[test]
    fn test_circumference() {
        let circle = Circle2::new(XY::ZERO, 2.0);
        let circ = circle.circumference();
        assert!((circ - 4.0 * core::f32::consts::PI).abs() < 1e-5);
    }

    #[test]
    fn test_contains() {
        let circle = Circle2::new(XY::ZERO, 2.0);
        assert!(circle.contains(XY::new(1.0, 0.0)));
        assert!(circle.contains(XY::new(0.0, 1.5)));
        assert!(!circle.contains(XY::new(3.0, 0.0)));
    }

    #[test]
    fn test_on_boundary() {
        let circle = Circle2::new(XY::ZERO, 2.0);
        assert!(circle.on_boundary(XY::new(2.0, 0.0), 0.01));
        assert!(circle.on_boundary(XY::new(0.0, 2.0), 0.01));
        assert!(!circle.on_boundary(XY::new(1.0, 0.0), 0.01));
    }

    #[test]
    fn test_signed_distance() {
        let circle = Circle2::new(XY::ZERO, 2.0);
        assert!((circle.signed_distance(XY::new(1.0, 0.0)) + 1.0).abs() < 1e-5);
        assert!((circle.signed_distance(XY::new(3.0, 0.0)) - 1.0).abs() < 1e-5);
        assert!(circle.signed_distance(XY::new(2.0, 0.0)).abs() < 1e-5);
    }

    #[test]
    fn test_point_at() {
        let circle = Circle2::new(XY::ZERO, 2.0);
        let p0 = circle.point_at(0.0);
        assert!((p0.x - 2.0).abs() < 1e-5);
        assert!(p0.y.abs() < 1e-5);

        let p90 = circle.point_at(core::f32::consts::FRAC_PI_2);
        assert!(p90.x.abs() < 1e-5);
        assert!((p90.y - 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_translate() {
        let circle = Circle2::new(XY::ZERO, 2.0);
        let translated = circle.translate(XY::new(3.0, 4.0));
        assert_eq!(translated.center, XY::new(3.0, 4.0));
        assert_eq!(translated.radius, 2.0);
    }

    #[test]
    fn test_scale() {
        let circle = Circle2::new(XY::new(1.0, 1.0), 2.0);
        let scaled = circle.scale(1.5);
        assert_eq!(scaled.center, XY::new(1.0, 1.0));
        assert_eq!(scaled.radius, 3.0);
    }
}
