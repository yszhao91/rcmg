//! 旋转曲面

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 旋转曲面
///
/// 由一条母线绕轴线旋转生成
#[derive(Debug, Clone)]
pub struct SurfaceOfRevolution<T: FloatScalar = f32> {
    /// 轴线上的点
    pub origin: XYZ<T>,
    /// 轴线方向
    pub axis: XYZ<T>,
    /// 母线上的点（参数化）
    pub profile_points: Vec<XYZ<T>>,
}

impl<T: FloatScalar> SurfaceOfRevolution<T> {
    /// 创建旋转曲面
    pub fn new(origin: XYZ<T>, axis: XYZ<T>, profile_points: Vec<XYZ<T>>) -> Self {
        Self {
            origin,
            axis: axis.normalize(),
            profile_points,
        }
    }

    /// 在参数 (u, v) 处求值
    /// u: 旋转角度 [0, 2π]
    /// v: 母线参数 [0, 1]
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        if self.profile_points.is_empty() {
            return self.origin;
        }

        // 在母线上插值
        let profile_point = self.interpolate_profile(v);

        // 旋转
        self.rotate_point(profile_point, u)
    }

    /// 计算法向量
    pub fn normal(&self, u: T, v: T) -> XYZ<T> {
        let du = self.derivative_u(u, v);
        let dv = self.derivative_v(u, v);
        du.cross(dv).normalize()
    }

    /// U 方向偏导数
    pub fn derivative_u(&self, u: T, v: T) -> XYZ<T> {
        let h = T::from_f32(1e-5);
        let p1 = self.evaluate(u + h, v);
        let p0 = self.evaluate(u - h, v);
        (p1 - p0) / (h + h)
    }

    /// V 方向偏导数
    pub fn derivative_v(&self, u: T, v: T) -> XYZ<T> {
        let h = T::from_f32(1e-5);
        let p1 = self.evaluate(u, v + h);
        let p0 = self.evaluate(u, v - h);
        (p1 - p0) / (h + h)
    }

    /// 在母线上插值
    fn interpolate_profile(&self, v: T) -> XYZ<T> {
        let n = self.profile_points.len();
        if n == 0 {
            return self.origin;
        }
        if n == 1 {
            return self.profile_points[0];
        }

        let n_f32 = T::from_f32((n - 1) as f32);
        let t = v * n_f32;

        // 使用简单的线性搜索找到区间
        let mut i = 0_usize;
        while i < n - 2 && T::from_f32((i + 1) as f32) < t {
            i += 1;
        }

        let local_t = t - T::from_f32(i as f32);
        let p0 = self.profile_points[i];
        let p1 = self.profile_points[i + 1];

        p0 + (p1 - p0) * local_t
    }

    /// 旋转点
    fn rotate_point(&self, point: XYZ<T>, angle: T) -> XYZ<T> {
        let vec = point - self.origin;

        // 分解为平行和垂直分量
        let parallel = self.axis * vec.dot(self.axis);
        let perpendicular = vec - parallel;

        // 旋转垂直分量
        let (x_axis, y_axis) = self.get_local_frame();

        let x = perpendicular.dot(x_axis);
        let y = perpendicular.dot(y_axis);

        let cos_a = angle.cos();
        let sin_a = angle.sin();

        let rotated_perp = x_axis * (x * cos_a - y * sin_a) + y_axis * (x * sin_a + y * cos_a);

        self.origin + parallel + rotated_perp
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_revolution_sphere() {
        // 用半圆生成球面
        let mut profile = Vec::new();
        for i in 0..=10 {
            let t = std::f32::consts::PI * (i as f32) / 10.0;
            profile.push(XYZ::new(t.sin(), 0.0, t.cos()));
        }

        let surface =
            SurfaceOfRevolution::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), profile);

        let p = surface.evaluate(0.0, 0.5);
        let dist = p.length();
        assert!((dist - 1.0).abs() < 0.1);
    }

    #[test]
    fn test_revolution_normal() {
        let profile = vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 1.0)];

        let surface =
            SurfaceOfRevolution::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), profile);

        let normal = surface.normal(0.0, 0.5);
        assert!(normal.length() > 0.99);
        assert!(normal.length() < 1.01);
    }
}
