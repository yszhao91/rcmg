//! 圆柱曲面

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 圆柱曲面
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CylindricalSurface<T: FloatScalar = f32> {
    /// 轴线上的点
    pub origin: XYZ<T>,
    /// 轴线方向
    pub axis: XYZ<T>,
    /// 半径
    pub radius: T,
}

impl<T: FloatScalar> CylindricalSurface<T> {
    /// 创建圆柱曲面
    pub fn new(origin: XYZ<T>, axis: XYZ<T>, radius: T) -> Self {
        Self {
            origin,
            axis: axis.normalize(),
            radius,
        }
    }

    /// 沿 Z 轴的圆柱
    pub fn z_axis(radius: T) -> Self {
        Self {
            origin: XYZ::new(T::zero(), T::zero(), T::zero()),
            axis: XYZ::new(T::zero(), T::zero(), T::one()),
            radius,
        }
    }

    /// 在参数 (u, v) 处求值
    /// u: 角度参数 [0, 2π]
    /// v: 轴向参数
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        // 构造局部坐标系
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();

        self.origin
            + x_axis * (self.radius * cos_u)
            + y_axis * (self.radius * sin_u)
            + self.axis * v
    }

    /// 计算法向量
    pub fn normal(&self, u: T, _v: T) -> XYZ<T> {
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();

        (x_axis * cos_u + y_axis * sin_u).normalize()
    }

    /// U 方向偏导数
    pub fn derivative_u(&self, u: T, _v: T) -> XYZ<T> {
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();

        x_axis * (T::zero() - self.radius * sin_u) + y_axis * (self.radius * cos_u)
    }

    /// V 方向偏导数
    pub fn derivative_v(&self, _u: T, _v: T) -> XYZ<T> {
        self.axis
    }

    /// 获取局部坐标系
    fn get_local_frame(&self) -> (XYZ<T>, XYZ<T>) {
        // 构造垂直于轴的两个正交向量
        let x_axis = if self.axis.x.abs() > T::from_f32(0.9) {
            XYZ::new(T::zero(), T::one(), T::zero())
        } else {
            XYZ::new(T::one(), T::zero(), T::zero())
        };

        let x_axis = (x_axis - self.axis * x_axis.dot(self.axis)).normalize();
        let y_axis = self.axis.cross(x_axis);

        (x_axis, y_axis)
    }

    /// 点到圆柱轴的距离
    pub fn distance_to_axis(&self, point: XYZ<T>) -> T {
        let vec = point - self.origin;
        let proj = vec.dot(self.axis);
        let proj_point = self.origin + self.axis * proj;
        (point - proj_point).length()
    }

    /// 点到圆柱曲面的距离
    pub fn distance_to_surface(&self, point: XYZ<T>) -> T {
        (self.distance_to_axis(point) - self.radius).abs()
    }

    /// 判断点是否在圆柱曲面上
    pub fn contains_point(&self, point: XYZ<T>, tolerance: T) -> bool {
        self.distance_to_surface(point) < tolerance
    }

    /// 点投影到圆柱曲面
    pub fn project_point(&self, point: XYZ<T>) -> XYZ<T> {
        let vec = point - self.origin;
        let v = vec.dot(self.axis);
        let radial = vec - self.axis * v;
        let radial_normalized = radial.normalize();

        self.origin + self.axis * v + radial_normalized * self.radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cylinder_z_axis() {
        let cyl = CylindricalSurface::<f32>::z_axis(1.0);

        let p = cyl.evaluate(0.0, 0.0);
        assert!((p.x - 1.0).abs() < 1e-6);
        assert!(p.y.abs() < 1e-6);
        assert!(p.z.abs() < 1e-6);
    }

    #[test]
    fn test_cylinder_normal() {
        let cyl = CylindricalSurface::<f32>::z_axis(1.0);
        let normal = cyl.normal(0.0, 0.0);

        assert!((normal.x - 1.0).abs() < 1e-6);
        assert!(normal.y.abs() < 1e-6);
        assert!(normal.z.abs() < 1e-6);
    }

    #[test]
    fn test_cylinder_distance() {
        let cyl = CylindricalSurface::<f32>::z_axis(1.0);

        let point = XYZ::new(2.0, 0.0, 0.0);
        let dist = cyl.distance_to_axis(point);
        assert!((dist - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_cylinder_project() {
        let cyl = CylindricalSurface::<f32>::z_axis(1.0);

        let point = XYZ::new(2.0, 0.0, 1.0);
        let projected = cyl.project_point(point);

        assert!((projected.x - 1.0).abs() < 1e-6);
        assert!(projected.y.abs() < 1e-6);
        assert!((projected.z - 1.0).abs() < 1e-6);
    }
}
