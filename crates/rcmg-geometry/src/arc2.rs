//! 二维圆弧

use rcmg_core::XY;

/// 二维圆弧
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc2 {
    /// 圆心
    pub center: XY<f32>,
    /// 半径
    pub radius: f32,
    /// 起始角度（弧度）
    pub start_angle: f32,
    /// 终止角度（弧度）
    pub end_angle: f32,
}

impl Arc2 {
    /// 创建圆弧
    pub fn new(center: XY<f32>, radius: f32, start_angle: f32, end_angle: f32) -> Self {
        Self {
            center,
            radius,
            start_angle,
            end_angle,
        }
    }

    /// 从三点创建圆弧
    pub fn from_three_points(p1: XY<f32>, p2: XY<f32>, p3: XY<f32>) -> Option<Self> {
        // 计算圆心和半径
        let d = 2.0 * (p1.x * (p2.y - p3.y) + p2.x * (p3.y - p1.y) + p3.x * (p1.y - p2.y));
        if d.abs() < 1e-10 {
            return None; // 三点共线
        }

        let ux = ((p1.x * p1.x + p1.y * p1.y) * (p2.y - p3.y)
            + (p2.x * p2.x + p2.y * p2.y) * (p3.y - p1.y)
            + (p3.x * p3.x + p3.y * p3.y) * (p1.y - p2.y))
            / d;
        let uy = ((p1.x * p1.x + p1.y * p1.y) * (p3.x - p2.x)
            + (p2.x * p2.x + p2.y * p2.y) * (p1.x - p3.x)
            + (p3.x * p3.x + p3.y * p3.y) * (p2.x - p1.x))
            / d;

        let center = XY::new(ux, uy);
        let radius = (p1 - center).length();

        let start_angle = (p1.y - center.y).atan2(p1.x - center.x);
        let end_angle = (p3.y - center.y).atan2(p3.x - center.x);

        Some(Self::new(center, radius, start_angle, end_angle))
    }

    /// 计算弧长
    pub fn arc_length(&self) -> f32 {
        let angle_diff = self.angle_span();
        self.radius * angle_diff
    }

    /// 计算角度跨度（始终为正）
    pub fn angle_span(&self) -> f32 {
        let mut diff = self.end_angle - self.start_angle;
        if diff < 0.0 {
            diff += 2.0 * core::f32::consts::PI;
        }
        diff
    }

    /// 获取起点
    pub fn start_point(&self) -> XY<f32> {
        self.point_at(self.start_angle)
    }

    /// 获取终点
    pub fn end_point(&self) -> XY<f32> {
        self.point_at(self.end_angle)
    }

    /// 获取中点
    pub fn mid_point(&self) -> XY<f32> {
        let mid_angle = self.start_angle + self.angle_span() / 2.0;
        self.point_at(mid_angle)
    }

    /// 获取圆弧上的点（角度 theta）
    pub fn point_at(&self, theta: f32) -> XY<f32> {
        self.center + XY::new(self.radius * theta.cos(), self.radius * theta.sin())
    }

    /// 获取圆弧上的点（参数 t ∈ [0, 1]）
    pub fn point_at_param(&self, t: f32) -> XY<f32> {
        let theta = self.start_angle + t * self.angle_span();
        self.point_at(theta)
    }

    /// 获取切线方向（参数 t ∈ [0, 1]）
    pub fn tangent_at(&self, t: f32) -> XY<f32> {
        let theta = self.start_angle + t * self.angle_span();
        XY::new(-theta.sin(), theta.cos())
    }

    /// 判断角度是否在圆弧范围内
    pub fn contains_angle(&self, theta: f32) -> bool {
        let mut angle = theta;
        while angle < self.start_angle {
            angle += 2.0 * core::f32::consts::PI;
        }
        angle <= self.end_angle || (angle - 2.0 * core::f32::consts::PI) <= self.end_angle
    }

    /// 计算包围盒
    pub fn bounding_box(&self) -> (XY<f32>, XY<f32>) {
        let mut min_x = self.start_point().x.min(self.end_point().x);
        let mut max_x = self.start_point().x.max(self.end_point().x);
        let mut min_y = self.start_point().y.min(self.end_point().y);
        let mut max_y = self.start_point().y.max(self.end_point().y);

        // 检查是否包含关键角度（0, π/2, π, 3π/2）
        if self.contains_angle(0.0) {
            max_x = max_x.max(self.center.x + self.radius);
        }
        if self.contains_angle(core::f32::consts::FRAC_PI_2) {
            max_y = max_y.max(self.center.y + self.radius);
        }
        if self.contains_angle(core::f32::consts::PI) {
            min_x = min_x.min(self.center.x - self.radius);
        }
        if self.contains_angle(3.0 * core::f32::consts::FRAC_PI_2) {
            min_y = min_y.min(self.center.y - self.radius);
        }

        (XY::new(min_x, min_y), XY::new(max_x, max_y))
    }

    /// 平移圆弧
    pub fn translate(&self, offset: XY<f32>) -> Self {
        Self::new(
            self.center + offset,
            self.radius,
            self.start_angle,
            self.end_angle,
        )
    }

    /// 缩放圆弧
    pub fn scale(&self, factor: f32) -> Self {
        Self::new(
            self.center,
            self.radius * factor,
            self.start_angle,
            self.end_angle,
        )
    }

    /// 反转圆弧方向
    pub fn reverse(&self) -> Self {
        Self::new(self.center, self.radius, self.end_angle, self.start_angle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arc_creation() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        assert_eq!(arc.center, XY::ZERO);
        assert_eq!(arc.radius, 2.0);
    }

    #[test]
    fn test_arc_from_three_points() {
        let p1 = XY::new(1.0, 0.0);
        let p2 = XY::new(0.0, 1.0);
        let p3 = XY::new(-1.0, 0.0);
        let arc = Arc2::from_three_points(p1, p2, p3).unwrap();
        assert!((arc.center - XY::ZERO).length() < 1e-5);
        assert!((arc.radius - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_arc_length() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        let length = arc.arc_length();
        assert!((length - core::f32::consts::PI).abs() < 1e-5);
    }

    #[test]
    fn test_start_end_points() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        let start = arc.start_point();
        let end = arc.end_point();
        assert!((start - XY::new(2.0, 0.0)).length() < 1e-5);
        assert!((end - XY::new(0.0, 2.0)).length() < 1e-5);
    }

    #[test]
    fn test_mid_point() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        let mid = arc.mid_point();
        let expected = XY::new(2.0_f32.sqrt(), 2.0_f32.sqrt());
        assert!((mid - expected).length() < 1e-5);
    }

    #[test]
    fn test_point_at_param() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        let p0 = arc.point_at_param(0.0);
        let p1 = arc.point_at_param(1.0);
        assert!((p0 - arc.start_point()).length() < 1e-5);
        assert!((p1 - arc.end_point()).length() < 1e-5);
    }

    #[test]
    fn test_contains_angle() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        assert!(arc.contains_angle(0.0));
        assert!(arc.contains_angle(core::f32::consts::FRAC_PI_4));
        assert!(arc.contains_angle(core::f32::consts::FRAC_PI_2));
    }

    #[test]
    fn test_translate() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        let translated = arc.translate(XY::new(3.0, 4.0));
        assert_eq!(translated.center, XY::new(3.0, 4.0));
    }

    #[test]
    fn test_reverse() {
        let arc = Arc2::new(XY::ZERO, 2.0, 0.0, core::f32::consts::FRAC_PI_2);
        let reversed = arc.reverse();
        assert_eq!(reversed.start_angle, arc.end_angle);
        assert_eq!(reversed.end_angle, arc.start_angle);
    }
}
