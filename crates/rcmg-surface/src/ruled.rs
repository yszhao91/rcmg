//! 直纹面

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 直纹面
///
/// 由两条导线之间的直线段生成
#[derive(Debug, Clone)]
pub struct RuledSurface<T: FloatScalar = f32> {
    /// 第一条导线上的点
    pub curve1_points: Vec<XYZ<T>>,
    /// 第二条导线上的点
    pub curve2_points: Vec<XYZ<T>>,
}

impl<T: FloatScalar> RuledSurface<T> {
    /// 创建直纹面
    pub fn new(curve1_points: Vec<XYZ<T>>, curve2_points: Vec<XYZ<T>>) -> Self {
        Self {
            curve1_points,
            curve2_points,
        }
    }

    /// 在参数 (u, v) 处求值
    /// u: 导线参数 [0, 1]
    /// v: 直线段参数 [0, 1]
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        let p1 = self.interpolate_curve1(u);
        let p2 = self.interpolate_curve2(u);

        p1 + (p2 - p1) * v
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
    pub fn derivative_v(&self, u: T, _v: T) -> XYZ<T> {
        let p1 = self.interpolate_curve1(u);
        let p2 = self.interpolate_curve2(u);
        p2 - p1
    }

    /// 在第一条导线上插值
    fn interpolate_curve1(&self, u: T) -> XYZ<T> {
        self.interpolate_curve(&self.curve1_points, u)
    }

    /// 在第二条导线上插值
    fn interpolate_curve2(&self, u: T) -> XYZ<T> {
        self.interpolate_curve(&self.curve2_points, u)
    }

    /// 在曲线上插值
    fn interpolate_curve(&self, points: &[XYZ<T>], u: T) -> XYZ<T> {
        let n = points.len();
        if n == 0 {
            return XYZ::new(T::zero(), T::zero(), T::zero());
        }
        if n == 1 {
            return points[0];
        }

        let n_f32 = T::from_f32((n - 1) as f32);
        let t = u * n_f32;

        let mut i = 0_usize;
        while i < n - 2 && T::from_f32((i + 1) as f32) < t {
            i += 1;
        }

        let local_t = t - T::from_f32(i as f32);
        let p0 = points[i];
        let p1 = points[i + 1];

        p0 + (p1 - p0) * local_t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ruled_surface() {
        let curve1 = vec![XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let curve2 = vec![XYZ::new(0.0_f32, 1.0, 1.0), XYZ::new(1.0, 1.0, 1.0)];

        let surface = RuledSurface::new(curve1, curve2);

        let p = surface.evaluate(0.5, 0.5);
        assert!((p.x - 0.5).abs() < 1e-5);
        assert!((p.y - 0.5).abs() < 1e-5);
        assert!((p.z - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_ruled_normal() {
        let curve1 = vec![XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let curve2 = vec![XYZ::new(0.0_f32, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)];

        let surface = RuledSurface::new(curve1, curve2);

        let normal = surface.normal(0.5, 0.5);
        assert!(normal.length() > 0.99);
        assert!(normal.length() < 1.01);
    }
}
