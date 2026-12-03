//! 环面曲面

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 环面曲面
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToroidalSurface<T: FloatScalar = f32> {
    /// 中心点
    pub center: XYZ<T>,
    /// 轴线方向
    pub axis: XYZ<T>,
    /// 主半径（从中心到管道中心的距离）
    pub major_radius: T,
    /// 次半径（管道半径）
    pub minor_radius: T,
}

impl<T: FloatScalar> ToroidalSurface<T> {
    /// 创建环面
    pub fn new(center: XYZ<T>, axis: XYZ<T>, major_radius: T, minor_radius: T) -> Self {
        Self {
            center,
            axis: axis.normalize(),
            major_radius,
            minor_radius,
        }
    }

    /// 沿 Z 轴的环面
    pub fn z_axis(major_radius: T, minor_radius: T) -> Self {
        Self {
            center: XYZ::new(T::zero(), T::zero(), T::zero()),
            axis: XYZ::new(T::zero(), T::zero(), T::one()),
            major_radius,
            minor_radius,
        }
    }

    /// 在参数 (u, v) 处求值
    /// u: 主角度 [0, 2π]
    /// v: 次角度 [0, 2π]
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();
        let cos_v = v.cos();
        let sin_v = v.sin();

        let r = self.major_radius + self.minor_radius * cos_v;

        let x = r * cos_u;
        let y = r * sin_u;
        let z = self.minor_radius * sin_v;

        self.center + x_axis * x + y_axis * y + self.axis * z
    }

    /// 计算法向量
    pub fn normal(&self, u: T, v: T) -> XYZ<T> {
        let du = self.derivative_u(u, v);
        let dv = self.derivative_v(u, v);
        du.cross(dv).normalize()
    }

    /// U 方向偏导数
    pub fn derivative_u(&self, u: T, v: T) -> XYZ<T> {
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();
        let cos_v = v.cos();

        let r = self.major_radius + self.minor_radius * cos_v;

        let x = T::zero() - r * sin_u;
        let y = r * cos_u;

        x_axis * x + y_axis * y
    }

    /// V 方向偏导数
    pub fn derivative_v(&self, u: T, v: T) -> XYZ<T> {
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();
        let cos_v = v.cos();
        let sin_v = v.sin();

        let x = T::zero() - self.minor_radius * sin_v * cos_u;
        let y = T::zero() - self.minor_radius * sin_v * sin_u;
        let z = self.minor_radius * cos_v;

        x_axis * x + y_axis * y + self.axis * z
    }

    /// 获取局部坐标系
    fn get_local_frame(&self) -> (XYZ<T>, XYZ<T>) {
        let x_axis = if self.axis.x.abs() > T::from_f32(0.9) {
            XYZ::new(T::zero(), T::one(), T::zero())
        } else {
            XYZ::new(T::one(), T::zero(), T::zero())
        };

        let x_axis = (x_axis - self.axis * x_axis.dot(self.axis)).normalize();
        let y_axis = self.axis.cross(x_axis);

        (x_axis, y_axis)
    }

    /// 表面积
    pub fn area(&self) -> T {
        T::from_f32(4.0)
            * T::from_f32(std::f32::consts::PI * std::f32::consts::PI)
            * self.major_radius
            * self.minor_radius
    }

    /// 体积
    pub fn volume(&self) -> T {
        T::from_f32(2.0)
            * T::from_f32(std::f32::consts::PI * std::f32::consts::PI)
            * self.major_radius
            * self.minor_radius
            * self.minor_radius
    }

    /// 判断点是否在环面上（近似）
    pub fn contains_point(&self, point: XYZ<T>, tolerance: T) -> bool {
        let vec = point - self.center;
        let z = vec.dot(self.axis);
        let radial = vec - self.axis * z;
        let radial_dist = radial.length();

        let dist_to_tube_center = (radial_dist - self.major_radius).abs();
        let dist_to_surface =
            (dist_to_tube_center * dist_to_tube_center + z * z).sqrt() - self.minor_radius;

        dist_to_surface.abs() < tolerance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_torus_z_axis() {
        let torus = ToroidalSurface::<f32>::z_axis(2.0, 1.0);

        let p = torus.evaluate(0.0, 0.0);
        assert!((p.x - 3.0).abs() < 1e-5);
        assert!(p.y.abs() < 1e-6);
        assert!(p.z.abs() < 1e-6);
    }

    #[test]
    fn test_torus_normal() {
        let torus = ToroidalSurface::<f32>::z_axis(2.0, 1.0);
        let normal = torus.normal(0.0, 0.0);

        assert!(normal.length() > 0.99);
        assert!(normal.length() < 1.01);
    }

    #[test]
    fn test_torus_area() {
        let torus = ToroidalSurface::<f32>::z_axis(2.0, 1.0);
        let area = torus.area();

        let expected = 4.0 * std::f32::consts::PI * std::f32::consts::PI * 2.0 * 1.0;
        assert!((area - expected).abs() < 1e-4);
    }

    #[test]
    fn test_torus_contains() {
        let torus = ToroidalSurface::<f32>::z_axis(2.0, 1.0);

        let p = torus.evaluate(0.0, 0.0);
        assert!(torus.contains_point(p, 1e-4));
    }
}
