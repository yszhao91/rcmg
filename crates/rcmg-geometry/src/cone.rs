//! 三维圆锥

use rcmg_core::XYZ;

/// 三维圆锥
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
    /// 底面圆心
    pub base_center: XYZ<f32>,
    /// 底面半径
    pub base_radius: f32,
    /// 高度（沿 Y 轴正方向）
    pub height: f32,
}

impl Cone {
    /// 创建圆锥
    pub fn new(base_center: XYZ<f32>, base_radius: f32, height: f32) -> Self {
        Self {
            base_center,
            base_radius,
            height,
        }
    }

    /// 创建单位圆锥（底面在原点，半径1，高度1）
    pub fn unit() -> Self {
        Self::new(XYZ::ZERO, 1.0, 1.0)
    }

    /// 获取顶点位置
    pub fn apex(&self) -> XYZ<f32> {
        self.base_center + XYZ::new(0.0, self.height, 0.0)
    }

    /// 计算体积
    pub fn volume(&self) -> f32 {
        (1.0 / 3.0) * core::f32::consts::PI * self.base_radius * self.base_radius * self.height
    }

    /// 计算底面积
    pub fn base_area(&self) -> f32 {
        core::f32::consts::PI * self.base_radius * self.base_radius
    }

    /// 计算侧面积
    pub fn lateral_area(&self) -> f32 {
        let slant_height = self.slant_height();
        core::f32::consts::PI * self.base_radius * slant_height
    }

    /// 计算表面积（底面 + 侧面）
    pub fn surface_area(&self) -> f32 {
        self.base_area() + self.lateral_area()
    }

    /// 计算母线长度（斜高）
    pub fn slant_height(&self) -> f32 {
        (self.height * self.height + self.base_radius * self.base_radius).sqrt()
    }

    /// 计算半顶角（弧度）
    pub fn half_angle(&self) -> f32 {
        self.base_radius.atan2(self.height)
    }

    /// 判断点是否在圆锥内
    pub fn contains(&self, point: XYZ<f32>) -> bool {
        let rel = point - self.base_center;

        // 检查高度范围
        if rel.y < 0.0 || rel.y > self.height {
            return false;
        }

        // 计算该高度处的半径
        let t = 1.0 - rel.y / self.height;
        let radius_at_height = self.base_radius * t;

        // 检查是否在圆锥内
        let dist_sq = rel.x * rel.x + rel.z * rel.z;
        dist_sq <= radius_at_height * radius_at_height
    }

    /// 获取圆锥表面上的点（参数化）
    /// - `t`: 高度参数 [0, 1]，0 = 底面，1 = 顶点
    /// - `theta`: 角度参数 [0, 2π]
    pub fn point_at(&self, t: f32, theta: f32) -> XYZ<f32> {
        let y = t * self.height;
        let radius = self.base_radius * (1.0 - t);
        let x = radius * theta.cos();
        let z = radius * theta.sin();

        self.base_center + XYZ::new(x, y, z)
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> (XYZ<f32>, XYZ<f32>) {
        let min = XYZ::new(
            self.base_center.x - self.base_radius,
            self.base_center.y,
            self.base_center.z - self.base_radius,
        );
        let max = XYZ::new(
            self.base_center.x + self.base_radius,
            self.base_center.y + self.height,
            self.base_center.z + self.base_radius,
        );
        (min, max)
    }

    /// 平移圆锥
    pub fn translate(&self, offset: XYZ<f32>) -> Self {
        Self::new(self.base_center + offset, self.base_radius, self.height)
    }

    /// 缩放圆锥
    pub fn scale(&self, factor: f32) -> Self {
        Self::new(
            self.base_center,
            self.base_radius * factor,
            self.height * factor,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cone_creation() {
        let cone = Cone::new(XYZ::new(1.0, 2.0, 3.0), 2.0, 5.0);
        assert_eq!(cone.base_center, XYZ::new(1.0, 2.0, 3.0));
        assert_eq!(cone.base_radius, 2.0);
        assert_eq!(cone.height, 5.0);
    }

    #[test]
    fn test_unit_cone() {
        let cone = Cone::unit();
        assert_eq!(cone.base_center, XYZ::ZERO);
        assert_eq!(cone.base_radius, 1.0);
        assert_eq!(cone.height, 1.0);
    }

    #[test]
    fn test_apex() {
        let cone = Cone::new(XYZ::new(1.0, 2.0, 3.0), 2.0, 5.0);
        let apex = cone.apex();
        assert_eq!(apex, XYZ::new(1.0, 7.0, 3.0));
    }

    #[test]
    fn test_volume() {
        let cone = Cone::new(XYZ::ZERO, 3.0, 4.0);
        let volume = cone.volume();
        let expected = (1.0 / 3.0) * core::f32::consts::PI * 9.0 * 4.0;
        assert!((volume - expected).abs() < 1e-5);
    }

    #[test]
    fn test_surface_area() {
        let cone = Cone::new(XYZ::ZERO, 3.0, 4.0);
        let slant = 5.0; // 3-4-5 直角三角形
        let base_area = core::f32::consts::PI * 9.0;
        let lateral_area = core::f32::consts::PI * 3.0 * slant;
        let expected = base_area + lateral_area;
        assert!((cone.surface_area() - expected).abs() < 1e-4);
    }

    #[test]
    fn test_slant_height() {
        let cone = Cone::new(XYZ::ZERO, 3.0, 4.0);
        assert!((cone.slant_height() - 5.0).abs() < 1e-5);
    }

    #[test]
    fn test_half_angle() {
        let cone = Cone::new(XYZ::ZERO, 1.0, 1.0);
        let angle = cone.half_angle();
        assert!((angle - core::f32::consts::FRAC_PI_4).abs() < 1e-5);
    }

    #[test]
    fn test_contains() {
        let cone = Cone::new(XYZ::ZERO, 2.0, 4.0);

        // 底面中心
        assert!(cone.contains(XYZ::new(0.0, 0.0, 0.0)));

        // 中间高度
        assert!(cone.contains(XYZ::new(0.5, 2.0, 0.0)));

        // 顶点
        assert!(cone.contains(XYZ::new(0.0, 4.0, 0.0)));

        // 外部
        assert!(!cone.contains(XYZ::new(3.0, 0.0, 0.0)));
        assert!(!cone.contains(XYZ::new(0.0, 5.0, 0.0)));
        assert!(!cone.contains(XYZ::new(0.0, -1.0, 0.0)));
    }

    #[test]
    fn test_point_at() {
        let cone = Cone::new(XYZ::ZERO, 2.0, 4.0);

        // 底面边缘
        let p0 = cone.point_at(0.0, 0.0);
        assert!((p0.x - 2.0).abs() < 1e-5);
        assert!(p0.y.abs() < 1e-5);

        // 顶点
        let p1 = cone.point_at(1.0, 0.0);
        assert!(p1.x.abs() < 1e-5);
        assert!((p1.y - 4.0).abs() < 1e-5);
    }

    #[test]
    fn test_bounding_box() {
        let cone = Cone::new(XYZ::new(1.0, 2.0, 3.0), 2.0, 5.0);
        let (min, max) = cone.bounding_box();
        assert_eq!(min, XYZ::new(-1.0, 2.0, 1.0));
        assert_eq!(max, XYZ::new(3.0, 7.0, 5.0));
    }

    #[test]
    fn test_translate() {
        let cone = Cone::new(XYZ::ZERO, 2.0, 4.0);
        let translated = cone.translate(XYZ::new(5.0, 6.0, 7.0));
        assert_eq!(translated.base_center, XYZ::new(5.0, 6.0, 7.0));
        assert_eq!(translated.base_radius, 2.0);
        assert_eq!(translated.height, 4.0);
    }

    #[test]
    fn test_scale() {
        let cone = Cone::new(XYZ::ZERO, 2.0, 4.0);
        let scaled = cone.scale(2.0);
        assert_eq!(scaled.base_radius, 4.0);
        assert_eq!(scaled.height, 8.0);
    }
}
