//! 放样曲面

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 放样曲面
///
/// 由多条截面曲线插值生成
#[derive(Debug, Clone)]
pub struct LoftSurface<T: FloatScalar = f32> {
    /// 截面曲线列表（每条曲线是一组点）
    pub sections: Vec<Vec<XYZ<T>>>,
}

impl<T: FloatScalar> LoftSurface<T> {
    /// 创建放样曲面
    pub fn new(sections: Vec<Vec<XYZ<T>>>) -> Self {
        Self { sections }
    }

    /// 在参数 (u, v) 处求值
    /// u: 截面参数 [0, 1]
    /// v: 截面曲线参数 [0, 1]
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        if self.sections.is_empty() {
            return XYZ::new(T::zero(), T::zero(), T::zero());
        }

        if self.sections.len() == 1 {
            return self.interpolate_section(&self.sections[0], v);
        }

        // 在截面之间插值
        let n_f32 = T::from_f32((self.sections.len() - 1) as f32);
        let t = u * n_f32;

        let mut i = 0_usize;
        while i < self.sections.len() - 2 && T::from_f32((i + 1) as f32) < t {
            i += 1;
        }

        let local_t = t - T::from_f32(i as f32);

        let p1 = self.interpolate_section(&self.sections[i], v);
        let p2 = self.interpolate_section(&self.sections[i + 1], v);

        p1 + (p2 - p1) * local_t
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

    /// 在截面曲线上插值
    fn interpolate_section(&self, section: &[XYZ<T>], v: T) -> XYZ<T> {
        let n = section.len();
        if n == 0 {
            return XYZ::new(T::zero(), T::zero(), T::zero());
        }
        if n == 1 {
            return section[0];
        }

        let n_f32 = T::from_f32((n - 1) as f32);
        let t = v * n_f32;

        let mut i = 0_usize;
        while i < n - 2 && T::from_f32((i + 1) as f32) < t {
            i += 1;
        }

        let local_t = t - T::from_f32(i as f32);
        let p0 = section[i];
        let p1 = section[i + 1];

        p0 + (p1 - p0) * local_t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loft_two_sections() {
        let section1 = vec![XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let section2 = vec![XYZ::new(0.0_f32, 0.0, 1.0), XYZ::new(1.0, 0.0, 1.0)];

        let surface = LoftSurface::new(vec![section1, section2]);

        let p = surface.evaluate(0.5, 0.5);
        assert!((p.x - 0.5).abs() < 1e-5);
        assert!(p.y.abs() < 1e-6);
        assert!((p.z - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_loft_normal() {
        let section1 = vec![XYZ::new(0.0_f32, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let section2 = vec![XYZ::new(0.0_f32, 0.0, 1.0), XYZ::new(1.0, 0.0, 1.0)];

        let surface = LoftSurface::new(vec![section1, section2]);

        let normal = surface.normal(0.5, 0.5);
        assert!(normal.length() > 0.99);
        assert!(normal.length() < 1.01);
    }
}
