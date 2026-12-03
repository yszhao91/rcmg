//! 圆锥曲面

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 圆锥曲面
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConicalSurface<T: FloatScalar = f32> {
    /// 顶点
    pub apex: XYZ<T>,
    /// 轴线方向
    pub axis: XYZ<T>,
    /// 半角（弧度）
    pub half_angle: T,
}

impl<T: FloatScalar> ConicalSurface<T> {
    /// 创建圆锥曲面
    pub fn new(apex: XYZ<T>, axis: XYZ<T>, half_angle: T) -> Self {
        Self {
            apex,
            axis: axis.normalize(),
            half_angle,
        }
    }

    /// 沿 Z 轴的圆锥
    pub fn z_axis(half_angle: T) -> Self {
        Self {
            apex: XYZ::new(T::zero(), T::zero(), T::zero()),
            axis: XYZ::new(T::zero(), T::zero(), T::one()),
            half_angle,
        }
    }

    /// 在参数 (u, v) 处求值
    /// u: 角度参数 [0, 2π]
    /// v: 轴向参数（距离顶点的距离）
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();
        let radius = v * self.half_angle.tan();

        self.apex + x_axis * (radius * cos_u) + y_axis * (radius * sin_u) + self.axis * v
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
        let radius = v * self.half_angle.tan();

        x_axis * (T::zero() - radius * sin_u) + y_axis * (radius * cos_u)
    }

    /// V 方向偏导数
    pub fn derivative_v(&self, u: T, _v: T) -> XYZ<T> {
        let (x_axis, y_axis) = self.get_local_frame();

        let cos_u = u.cos();
        let sin_u = u.sin();
        let tan_angle = self.half_angle.tan();

        x_axis * (tan_angle * cos_u) + y_axis * (tan_angle * sin_u) + self.axis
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

    /// 点到圆锥曲面的距离（近似）
    pub fn distance_to_surface(&self, point: XYZ<T>) -> T {
        let vec = point - self.apex;
        let v = vec.dot(self.axis);

        if v < T::zero() {
            return vec.length();
        }

        let radial = vec - self.axis * v;
        let radial_dist = radial.length();
        let expected_radius = v * self.half_angle.tan();

        (radial_dist - expected_radius).abs()
    }

    /// 判断点是否在圆锥曲面上
    pub fn contains_point(&self, point: XYZ<T>, tolerance: T) -> bool {
        self.distance_to_surface(point) < tolerance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cone_z_axis() {
        let cone = ConicalSurface::<f32>::z_axis(std::f32::consts::PI / 4.0);

        let p = cone.evaluate(0.0, 1.0);
        assert!((p.x - 1.0).abs() < 1e-5);
        assert!(p.y.abs() < 1e-6);
        assert!((p.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cone_normal() {
        let cone = ConicalSurface::<f32>::z_axis(std::f32::consts::PI / 4.0);
        let normal = cone.normal(0.0, 1.0);

        // 法向量应该指向外侧
        assert!(normal.length() > 0.99);
        assert!(normal.length() < 1.01);
    }

    #[test]
    fn test_cone_contains() {
        let cone = ConicalSurface::<f32>::z_axis(std::f32::consts::PI / 4.0);

        let p = cone.evaluate(0.0, 1.0);
        assert!(cone.contains_point(p, 1e-5));
    }
}
