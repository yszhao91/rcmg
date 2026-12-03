//! 基础几何原语
//!
//! 提供线、平面、圆等基础几何对象。
//!
//! 注意：Point2 和 Point3 类型已移至 `point` 模块。

use rcmg_core::{FloatScalar, XYZ};

/// 三维直线
///
/// 由一个点和一个方向定义
///
/// # 示例
///
/// ```
/// use rcmg_geometry::primitives::Line3;
/// use rcmg_core::XYZ;
///
/// let line = Line3::new(
///     XYZ::new(0.0, 0.0, 0.0),
///     XYZ::new(1.0, 0.0, 0.0),
/// );
///
/// let point = line.point_at(2.0);
/// assert_eq!(point, XYZ::new(2.0, 0.0, 0.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line3<T: FloatScalar = f32> {
    /// 直线上的一个点
    pub origin: XYZ<T>,
    /// 直线的方向（单位向量）
    pub direction: XYZ<T>,
}

impl<T: FloatScalar> Line3<T> {
    /// 创建新直线
    pub fn new(origin: XYZ<T>, direction: XYZ<T>) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }

    /// 从两点创建直线
    pub fn from_points(p1: XYZ<T>, p2: XYZ<T>) -> Self {
        Self::new(p1, p2 - p1)
    }

    /// 获取直线上参数为 t 的点
    pub fn point_at(&self, t: T) -> XYZ<T> {
        self.origin + self.direction * t
    }

    /// 计算点到直线的距离
    pub fn distance_to_point(&self, point: XYZ<T>) -> T {
        let v = point - self.origin;
        let proj = v.dot(self.direction);
        let closest = self.origin + self.direction * proj;
        (point - closest).length()
    }

    /// 计算点在直线上的投影点
    pub fn project_point(&self, point: XYZ<T>) -> XYZ<T> {
        let v = point - self.origin;
        let t = v.dot(self.direction);
        self.point_at(t)
    }
}

/// 三维平面的兼容名称。
///
/// # 示例
///
/// ```
/// use rcmg_geometry::primitives::Plane3;
/// use rcmg_core::XYZ;
///
/// let plane = Plane3::from_normal_distance(XYZ::new(0.0, 1.0, 0.0), 0.0);
/// let distance = plane.distance_to_point(XYZ::new(0.0, 5.0, 0.0));
/// assert!((distance - 5.0).abs() < 1e-6);
/// ```
///
/// 实际数据结构由 [`crate::Plane`] 唯一拥有，本别名只保留旧调用路径。
pub type Plane3 = crate::Plane<f32>;

/// 三维圆
///
/// 由中心点、法向量和半径定义
///
/// # 示例
///
/// ```
/// use rcmg_geometry::primitives::Circle3;
/// use rcmg_core::XYZ;
///
/// let circle = Circle3::new(
///     XYZ::new(0.0, 0.0, 0.0),
///     XYZ::new(0.0, 0.0, 1.0),
///     1.0,
/// );
///
/// assert_eq!(circle.radius, 1.0);
/// assert_eq!(circle.circumference(), 2.0 * std::f32::consts::PI);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle3 {
    /// 圆心
    pub center: XYZ<f32>,
    /// 法向量（单位向量）
    pub normal: XYZ<f32>,
    /// 半径
    pub radius: f32,
}

impl Circle3 {
    /// 创建新圆
    pub fn new(center: XYZ<f32>, normal: XYZ<f32>, radius: f32) -> Self {
        Self {
            center,
            normal: normal.normalize(),
            radius,
        }
    }

    /// 计算圆的周长
    pub fn circumference(&self) -> f32 {
        2.0 * core::f32::consts::PI * self.radius
    }

    /// 计算圆的面积
    pub fn area(&self) -> f32 {
        core::f32::consts::PI * self.radius * self.radius
    }

    /// 获取圆上参数为 t 的点（t ∈ [0, 2π]）
    pub fn point_at(&self, t: f32) -> XYZ<f32> {
        // 构造圆所在平面的两个正交基向量
        let u = if self.normal.x.abs() < 0.9 {
            XYZ::new(1.0, 0.0, 0.0).cross(self.normal).normalize()
        } else {
            XYZ::new(0.0, 1.0, 0.0).cross(self.normal).normalize()
        };
        let v = self.normal.cross(u);

        self.center + u * (self.radius * t.cos()) + v * (self.radius * t.sin())
    }

    /// 判断点是否在圆上（带容差）
    pub fn contains_point(&self, point: XYZ<f32>, epsilon: f32) -> bool {
        let to_point = point - self.center;
        let dist_to_plane = to_point.dot(self.normal).abs();
        let dist_to_center = to_point.length();

        dist_to_plane < epsilon && (dist_to_center - self.radius).abs() < epsilon
    }
}

#[cfg(test)]
mod tests;
