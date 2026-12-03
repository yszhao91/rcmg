//! 二维椭圆

use rcmg_core::XY;

/// 二维椭圆
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse2 {
    /// 椭圆中心
    pub center: XY<f32>,
    /// 长半轴（a）
    pub semi_major: f32,
    /// 短半轴（b）
    pub semi_minor: f32,
    /// 旋转角度（弧度，逆时针）
    pub rotation: f32,
}

impl Ellipse2 {
    /// 创建椭圆
    pub fn new(center: XY<f32>, semi_major: f32, semi_minor: f32, rotation: f32) -> Self {
        Self {
            center,
            semi_major,
            semi_minor,
            rotation,
        }
    }

    /// 创建轴对齐椭圆（无旋转）
    pub fn axis_aligned(center: XY<f32>, semi_major: f32, semi_minor: f32) -> Self {
        Self::new(center, semi_major, semi_minor, 0.0)
    }

    /// 单位圆（特殊椭圆）
    pub fn unit_circle() -> Self {
        Self::new(XY::ZERO, 1.0, 1.0, 0.0)
    }

    /// 计算面积
    pub fn area(&self) -> f32 {
        core::f32::consts::PI * self.semi_major * self.semi_minor
    }

    /// 计算周长（Ramanujan 近似）
    pub fn circumference(&self) -> f32 {
        let a = self.semi_major;
        let b = self.semi_minor;
        let h = ((a - b) * (a - b)) / ((a + b) * (a + b));
        core::f32::consts::PI * (a + b) * (1.0 + (3.0 * h) / (10.0 + (4.0 - 3.0 * h).sqrt()))
    }

    /// 计算离心率
    pub fn eccentricity(&self) -> f32 {
        let a = self.semi_major;
        let b = self.semi_minor;
        if a > b {
            ((a * a - b * b) / (a * a)).sqrt()
        } else {
            0.0
        }
    }

    /// 计算焦距
    pub fn focal_distance(&self) -> f32 {
        let a = self.semi_major;
        let b = self.semi_minor;
        if a > b { (a * a - b * b).sqrt() } else { 0.0 }
    }

    /// 获取椭圆上的点（参数 t ∈ [0, 2π]）
    pub fn point_at(&self, t: f32) -> XY<f32> {
        let cos_t = t.cos();
        let sin_t = t.sin();
        let cos_r = self.rotation.cos();
        let sin_r = self.rotation.sin();

        let x = self.semi_major * cos_t;
        let y = self.semi_minor * sin_t;

        // 旋转
        let x_rot = x * cos_r - y * sin_r;
        let y_rot = x * sin_r + y * cos_r;

        self.center + XY::new(x_rot, y_rot)
    }

    /// 获取椭圆上的切线方向（参数 t）
    pub fn tangent_at(&self, t: f32) -> XY<f32> {
        let cos_t = t.cos();
        let sin_t = t.sin();
        let cos_r = self.rotation.cos();
        let sin_r = self.rotation.sin();

        let dx = -self.semi_major * sin_t;
        let dy = self.semi_minor * cos_t;

        // 旋转
        let dx_rot = dx * cos_r - dy * sin_r;
        let dy_rot = dx * sin_r + dy * cos_r;

        XY::new(dx_rot, dy_rot).normalize()
    }

    /// 判断点是否在椭圆内（近似）
    pub fn contains(&self, point: XY<f32>) -> bool {
        // 将点转换到椭圆局部坐标系
        let p = point - self.center;
        let cos_r = self.rotation.cos();
        let sin_r = self.rotation.sin();

        let x = p.x * cos_r + p.y * sin_r;
        let y = -p.x * sin_r + p.y * cos_r;

        // 椭圆方程：(x/a)² + (y/b)² <= 1
        let term = (x / self.semi_major).powi(2) + (y / self.semi_minor).powi(2);
        term <= 1.0
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> (XY<f32>, XY<f32>) {
        let cos_r = self.rotation.cos();
        let sin_r = self.rotation.sin();

        let a = self.semi_major;
        let b = self.semi_minor;

        // 旋转椭圆的包围盒半宽高
        let half_width = (a * a * cos_r * cos_r + b * b * sin_r * sin_r).sqrt();
        let half_height = (a * a * sin_r * sin_r + b * b * cos_r * cos_r).sqrt();

        let min = self.center - XY::new(half_width, half_height);
        let max = self.center + XY::new(half_width, half_height);
        (min, max)
    }

    /// 平移椭圆
    pub fn translate(&self, offset: XY<f32>) -> Self {
        Self::new(
            self.center + offset,
            self.semi_major,
            self.semi_minor,
            self.rotation,
        )
    }

    /// 缩放椭圆
    pub fn scale(&self, factor: f32) -> Self {
        Self::new(
            self.center,
            self.semi_major * factor,
            self.semi_minor * factor,
            self.rotation,
        )
    }

    /// 旋转椭圆
    pub fn rotate(&self, angle: f32) -> Self {
        Self::new(
            self.center,
            self.semi_major,
            self.semi_minor,
            self.rotation + angle,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ellipse_creation() {
        let ellipse = Ellipse2::new(XY::new(1.0, 2.0), 3.0, 2.0, 0.0);
        assert_eq!(ellipse.center, XY::new(1.0, 2.0));
        assert_eq!(ellipse.semi_major, 3.0);
        assert_eq!(ellipse.semi_minor, 2.0);
    }

    #[test]
    fn test_unit_circle() {
        let ellipse = Ellipse2::unit_circle();
        assert_eq!(ellipse.semi_major, 1.0);
        assert_eq!(ellipse.semi_minor, 1.0);
    }

    #[test]
    fn test_area() {
        let ellipse = Ellipse2::axis_aligned(XY::ZERO, 3.0, 2.0);
        let area = ellipse.area();
        assert!((area - 6.0 * core::f32::consts::PI).abs() < 1e-5);
    }

    #[test]
    fn test_eccentricity() {
        let ellipse = Ellipse2::axis_aligned(XY::ZERO, 5.0, 3.0);
        let e = ellipse.eccentricity();
        assert!((e - 0.8).abs() < 0.01);
    }

    #[test]
    fn test_point_at() {
        let ellipse = Ellipse2::axis_aligned(XY::ZERO, 3.0, 2.0);
        let p0 = ellipse.point_at(0.0);
        assert!((p0.x - 3.0).abs() < 1e-5);
        assert!(p0.y.abs() < 1e-5);

        let p90 = ellipse.point_at(core::f32::consts::FRAC_PI_2);
        assert!(p90.x.abs() < 1e-5);
        assert!((p90.y - 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_contains() {
        let ellipse = Ellipse2::axis_aligned(XY::ZERO, 3.0, 2.0);
        assert!(ellipse.contains(XY::new(1.0, 1.0)));
        assert!(ellipse.contains(XY::new(2.0, 0.0)));
        assert!(!ellipse.contains(XY::new(3.0, 2.0)));
    }

    #[test]
    fn test_translate() {
        let ellipse = Ellipse2::axis_aligned(XY::ZERO, 3.0, 2.0);
        let translated = ellipse.translate(XY::new(5.0, 5.0));
        assert_eq!(translated.center, XY::new(5.0, 5.0));
    }

    #[test]
    fn test_scale() {
        let ellipse = Ellipse2::axis_aligned(XY::ZERO, 3.0, 2.0);
        let scaled = ellipse.scale(2.0);
        assert_eq!(scaled.semi_major, 6.0);
        assert_eq!(scaled.semi_minor, 4.0);
    }
}
