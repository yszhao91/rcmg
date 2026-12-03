//! 拉伸曲面

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 拉伸曲面
///
/// 由一条轮廓线沿方向拉伸生成
#[derive(Debug, Clone)]
pub struct ExtrusionSurface<T: FloatScalar = f32> {
    /// 轮廓线上的点
    pub profile_points: Vec<XYZ<T>>,
    /// 拉伸方向
    pub direction: XYZ<T>,
}

impl<T: FloatScalar> ExtrusionSurface<T> {
    /// 创建拉伸曲面
    pub fn new(profile_points: Vec<XYZ<T>>, direction: XYZ<T>) -> Self {
        Self {
            profile_points,
            direction,
        }
    }

    /// 在参数 (u, v) 处求值
    /// u: 轮廓线参数 [0, 1]
    /// v: 拉伸距离
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        let profile_point = self.interpolate_profile(u);
        profile_point + self.direction * v
    }

    /// 计算法向量
    pub fn normal(&self, u: T, v: T) -> XYZ<T> {
        let du = self.derivative_u(u, v);
        let dv = self.derivative_v(u, v);
        du.cross(dv).normalize()
    }

    /// U 方向偏导数
    pub fn derivative_u(&self, u: T, _v: T) -> XYZ<T> {
        let h = T::from_f32(1e-5);
        let p1 = self.interpolate_profile(u + h);
        let p0 = self.interpolate_profile(u - h);
        (p1 - p0) / (h + h)
    }

    /// V 方向偏导数
    pub fn derivative_v(&self, _u: T, _v: T) -> XYZ<T> {
        self.direction
    }

    /// 在轮廓线上插值
    fn interpolate_profile(&self, u: T) -> XYZ<T> {
        let n = self.profile_points.len();
        if n == 0 {
            return XYZ::new(T::zero(), T::zero(), T::zero());
        }
        if n == 1 {
            return self.profile_points[0];
        }

        let n_f32 = T::from_f32((n - 1) as f32);
        let t = u * n_f32;

        let mut i = 0_usize;
        while i < n - 2 && T::from_f32((i + 1) as f32) < t {
            i += 1;
        }

        let local_t = t - T::from_f32(i as f32);
        let p0 = self.profile_points[i];
        let p1 = self.profile_points[i + 1];

        p0 + (p1 - p0) * local_t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extrusion_line() {
        let profile = vec![XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let surface = ExtrusionSurface::new(profile, XYZ::new(0.0, 0.0, 1.0));

        let p = surface.evaluate(0.5, 1.0);
        assert!((p.x - 0.5).abs() < 1e-5);
        assert!(p.y.abs() < 1e-6);
        assert!((p.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_extrusion_normal() {
        let profile = vec![XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let surface = ExtrusionSurface::new(profile, XYZ::new(0.0, 0.0, 1.0));

        let normal = surface.normal(0.5, 0.5);
        assert!(normal.length() > 0.99);
        assert!(normal.length() < 1.01);
    }
}
