//! 平面曲面
//!
//! 最简单的曲面类型，由一个点和法向量定义

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 平面曲面
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneSurface<T: FloatScalar = f32> {
    /// 平面上的原点
    pub origin: XYZ<T>,
    /// U 方向向量
    pub u_axis: XYZ<T>,
    /// V 方向向量
    pub v_axis: XYZ<T>,
}

impl<T: FloatScalar> PlaneSurface<T> {
    /// 创建平面曲面
    pub fn new(origin: XYZ<T>, u_axis: XYZ<T>, v_axis: XYZ<T>) -> Self {
        Self {
            origin,
            u_axis: u_axis.normalize(),
            v_axis: v_axis.normalize(),
        }
    }

    /// 从点和法向量创建
    pub fn from_point_normal(origin: XYZ<T>, normal: XYZ<T>) -> Self {
        let normal = normal.normalize();

        // 构造正交基
        let u_axis = if normal.x.abs() > T::from_f32(0.9) {
            XYZ::new(T::zero(), T::one(), T::zero())
        } else {
            XYZ::new(T::one(), T::zero(), T::zero())
        };

        let u_axis = (u_axis - normal * u_axis.dot(normal)).normalize();
        let v_axis = normal.cross(u_axis);

        Self {
            origin,
            u_axis,
            v_axis,
        }
    }

    /// 从三个点创建
    pub fn from_three_points(p0: XYZ<T>, p1: XYZ<T>, p2: XYZ<T>) -> Self {
        let u_axis = (p1 - p0).normalize();
        let v_dir = p2 - p0;
        let normal = u_axis.cross(v_dir).normalize();
        let v_axis = normal.cross(u_axis);

        Self {
            origin: p0,
            u_axis,
            v_axis,
        }
    }

    /// XY 平面
    pub fn xy() -> Self {
        Self {
            origin: XYZ::new(T::zero(), T::zero(), T::zero()),
            u_axis: XYZ::new(T::one(), T::zero(), T::zero()),
            v_axis: XYZ::new(T::zero(), T::one(), T::zero()),
        }
    }

    /// XZ 平面
    pub fn xz() -> Self {
        Self {
            origin: XYZ::new(T::zero(), T::zero(), T::zero()),
            u_axis: XYZ::new(T::one(), T::zero(), T::zero()),
            v_axis: XYZ::new(T::zero(), T::zero(), T::one()),
        }
    }

    /// YZ 平面
    pub fn yz() -> Self {
        Self {
            origin: XYZ::new(T::zero(), T::zero(), T::zero()),
            u_axis: XYZ::new(T::zero(), T::one(), T::zero()),
            v_axis: XYZ::new(T::zero(), T::zero(), T::one()),
        }
    }

    /// 在参数 (u, v) 处求值
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        self.origin + self.u_axis * u + self.v_axis * v
    }

    /// 计算法向量
    pub fn normal(&self, _u: T, _v: T) -> XYZ<T> {
        self.u_axis.cross(self.v_axis).normalize()
    }

    /// U 方向偏导数
    pub fn derivative_u(&self, _u: T, _v: T) -> XYZ<T> {
        self.u_axis
    }

    /// V 方向偏导数
    pub fn derivative_v(&self, _u: T, _v: T) -> XYZ<T> {
        self.v_axis
    }

    /// 点到平面的距离
    pub fn distance_to_point(&self, point: XYZ<T>) -> T {
        let normal = self.normal(T::zero(), T::zero());
        (point - self.origin).dot(normal).abs()
    }

    /// 点在平面上的投影
    pub fn project_point(&self, point: XYZ<T>) -> XYZ<T> {
        let normal = self.normal(T::zero(), T::zero());
        let dist = (point - self.origin).dot(normal);
        point - normal * dist
    }

    /// 点投影到平面的参数坐标
    pub fn project_point_uv(&self, point: XYZ<T>) -> (T, T) {
        let projected = self.project_point(point);
        let vec = projected - self.origin;
        let u = vec.dot(self.u_axis);
        let v = vec.dot(self.v_axis);
        (u, v)
    }

    /// 判断点是否在平面上
    pub fn contains_point(&self, point: XYZ<T>, tolerance: T) -> bool {
        self.distance_to_point(point) < tolerance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plane_xy() {
        let plane = PlaneSurface::<f32>::xy();

        let p = plane.evaluate(1.0, 2.0);
        assert!((p.x - 1.0).abs() < 1e-6);
        assert!((p.y - 2.0).abs() < 1e-6);
        assert!(p.z.abs() < 1e-6);
    }

    #[test]
    fn test_plane_normal() {
        let plane = PlaneSurface::<f32>::xy();
        let normal = plane.normal(0.0, 0.0);

        assert!((normal.x).abs() < 1e-6);
        assert!((normal.y).abs() < 1e-6);
        assert!((normal.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_plane_from_three_points() {
        let p0 = XYZ::new(0.0_f32, 0.0, 0.0);
        let p1 = XYZ::new(1.0, 0.0, 0.0);
        let p2 = XYZ::new(0.0, 1.0, 0.0);

        let plane = PlaneSurface::from_three_points(p0, p1, p2);

        assert!(plane.contains_point(p0, 1e-6));
        assert!(plane.contains_point(p1, 1e-6));
        assert!(plane.contains_point(p2, 1e-6));
    }

    #[test]
    fn test_plane_project_point() {
        let plane = PlaneSurface::<f32>::xy();
        let point = XYZ::new(1.0, 2.0, 3.0);

        let projected = plane.project_point(point);
        assert!((projected.x - 1.0).abs() < 1e-6);
        assert!((projected.y - 2.0).abs() < 1e-6);
        assert!(projected.z.abs() < 1e-6);
    }

    #[test]
    fn test_plane_distance() {
        let plane = PlaneSurface::<f32>::xy();
        let point = XYZ::new(1.0, 2.0, 3.0);

        let dist = plane.distance_to_point(point);
        assert!((dist - 3.0).abs() < 1e-6);
    }
}
