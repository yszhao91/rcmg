//! 球面曲面

mod patch_chart;

use rcmg_core::{FloatScalar, XYZ};

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 球面曲面
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphericalSurface<T: FloatScalar = f32> {
    /// 球心
    pub center: XYZ<T>,
    /// 半径
    pub radius: T,
    /// 经度零点方向。
    pub u_axis: XYZ<T>,
    /// 经度四分之一周期方向。
    pub v_axis: XYZ<T>,
    /// 纬度正极方向。
    pub pole_axis: XYZ<T>,
}

impl<T: FloatScalar> SphericalSurface<T> {
    /// 创建球面
    pub fn new(center: XYZ<T>, radius: T) -> Self {
        Self {
            center,
            radius,
            u_axis: XYZ::new(T::one(), T::zero(), T::zero()),
            v_axis: XYZ::new(T::zero(), T::one(), T::zero()),
            pole_axis: XYZ::new(T::zero(), T::zero(), T::one()),
        }
    }

    /// 使用局部正交参数标架创建球面。
    ///
    /// `u_reference` 会先投影到极轴法平面；退化标架返回 `None`。
    pub fn from_frame(
        center: XYZ<T>,
        radius: T,
        u_reference: XYZ<T>,
        pole_axis: XYZ<T>,
    ) -> Option<Self> {
        let threshold = T::from_f32(1.0e-6);
        if pole_axis.length() <= threshold {
            return None;
        }
        let pole_axis = pole_axis.normalize();
        let u_axis = u_reference - pole_axis * u_reference.dot(pole_axis);
        if u_axis.length() <= threshold {
            return None;
        }
        let u_axis = u_axis.normalize();
        let v_axis = pole_axis.cross(u_axis).normalize();
        Some(Self {
            center,
            radius,
            u_axis,
            v_axis,
            pole_axis,
        })
    }

    /// 单位球面
    pub fn unit() -> Self {
        Self::new(XYZ::new(T::zero(), T::zero(), T::zero()), T::one())
    }

    /// 在参数 (u, v) 处求值
    /// u: 经度 [0, 2π]
    /// v: 纬度 [-π/2, π/2]
    pub fn evaluate(&self, u: T, v: T) -> XYZ<T> {
        let cos_v = v.cos();
        let sin_v = v.sin();
        let cos_u = u.cos();
        let sin_u = u.sin();

        let x = self.radius * cos_v * cos_u;
        let y = self.radius * cos_v * sin_u;
        let z = self.radius * sin_v;

        self.center + self.u_axis * x + self.v_axis * y + self.pole_axis * z
    }

    /// 计算法向量（指向外侧）
    pub fn normal(&self, u: T, v: T) -> XYZ<T> {
        let point = self.evaluate(u, v);
        (point - self.center).normalize()
    }

    /// U 方向偏导数
    pub fn derivative_u(&self, u: T, v: T) -> XYZ<T> {
        let cos_v = v.cos();
        let sin_u = u.sin();
        let cos_u = u.cos();

        let x = T::zero() - self.radius * cos_v * sin_u;
        let y = self.radius * cos_v * cos_u;
        let z = T::zero();

        self.u_axis * x + self.v_axis * y + self.pole_axis * z
    }

    /// V 方向偏导数
    pub fn derivative_v(&self, u: T, v: T) -> XYZ<T> {
        let sin_v = v.sin();
        let cos_v = v.cos();
        let cos_u = u.cos();
        let sin_u = u.sin();

        let x = T::zero() - self.radius * sin_v * cos_u;
        let y = T::zero() - self.radius * sin_v * sin_u;
        let z = self.radius * cos_v;

        self.u_axis * x + self.v_axis * y + self.pole_axis * z
    }

    /// 点到球面的距离
    pub fn distance_to_surface(&self, point: XYZ<T>) -> T {
        ((point - self.center).length() - self.radius).abs()
    }

    /// 判断点是否在球面上
    pub fn contains_point(&self, point: XYZ<T>, tolerance: T) -> bool {
        self.distance_to_surface(point) < tolerance
    }

    /// 点投影到球面
    pub fn project_point(&self, point: XYZ<T>) -> XYZ<T> {
        let dir = (point - self.center).normalize();
        self.center + dir * self.radius
    }

    /// 点投影到球面的参数坐标
    pub fn project_point_uv(&self, point: XYZ<T>) -> (T, T) {
        let dir = (point - self.center).normalize();

        let u = dir.dot(self.v_axis).atan2(dir.dot(self.u_axis));
        let v = dir
            .dot(self.pole_axis)
            .clamp(T::zero() - T::one(), T::one())
            .asin();

        (u, v)
    }

    /// 将点投影到球面参数域，并在实际浮点求值语义下精化三维残差。
    ///
    /// 解析反求给出初值；随后以二参数 Gauss-Newton 步修正大坐标平移下的
    /// 舍入误差。接近极点、参数雅可比退化时保留解析结果，不伪造精度。
    pub fn project_point_uv_refined(&self, point: XYZ<T>) -> (T, T) {
        let (mut best_u, mut best_v) = self.project_point_uv(point);
        let mut best_residual = (self.evaluate(best_u, best_v) - point).length();
        let singular_threshold = T::from_f32(1.0e-12);
        let half = T::from_f32(0.5);

        for _ in 0..4 {
            let surface_point = self.evaluate(best_u, best_v);
            let residual = point - surface_point;
            let tangent_u = self.derivative_u(best_u, best_v);
            let tangent_v = self.derivative_v(best_u, best_v);
            let uu = tangent_u.dot(tangent_u);
            let uv = tangent_u.dot(tangent_v);
            let vv = tangent_v.dot(tangent_v);
            let determinant = uu * vv - uv * uv;
            if determinant.abs() <= singular_threshold {
                break;
            }
            let right_u = residual.dot(tangent_u);
            let right_v = residual.dot(tangent_v);
            let delta_u = (right_u * vv - right_v * uv) / determinant;
            let delta_v = (right_v * uu - right_u * uv) / determinant;

            let mut accepted = None;
            let mut scale = T::one();
            for _ in 0..3 {
                let candidate_u = best_u + delta_u * scale;
                let candidate_v = best_v + delta_v * scale;
                let candidate_residual = (self.evaluate(candidate_u, candidate_v) - point).length();
                if candidate_residual < best_residual {
                    accepted = Some((candidate_u, candidate_v, candidate_residual));
                    break;
                }
                scale = scale * half;
            }
            let Some((candidate_u, candidate_v, candidate_residual)) = accepted else {
                break;
            };
            best_u = candidate_u;
            best_v = candidate_v;
            best_residual = candidate_residual;
        }

        // 大坐标平移会使多个相邻参数落到不同的 f32 世界坐标格点。
        // 在解析/连续优化之后，仅接受残差更小的邻近离散参数。
        let mut step = T::from_f32(f32::EPSILON * 0.5);
        let zero = T::zero();
        let two = T::from_f32(2.0);
        for _ in 0..5 {
            let negative_step = zero - step;
            let candidates = [
                (negative_step, zero),
                (step, zero),
                (zero, negative_step),
                (zero, step),
                (negative_step, negative_step),
                (negative_step, step),
                (step, negative_step),
                (step, step),
            ];
            for (offset_u, offset_v) in candidates {
                let candidate_u = best_u + offset_u;
                let candidate_v = best_v + offset_v;
                let candidate_residual = (self.evaluate(candidate_u, candidate_v) - point).length();
                if candidate_residual < best_residual {
                    best_u = candidate_u;
                    best_v = candidate_v;
                    best_residual = candidate_residual;
                }
            }
            step = step * two;
        }
        (best_u, best_v)
    }

    /// 表面积
    pub fn area(&self) -> T {
        T::from_f32(4.0) * T::from_f32(std::f32::consts::PI) * self.radius * self.radius
    }

    /// 体积
    pub fn volume(&self) -> T {
        T::from_f32(4.0 / 3.0)
            * T::from_f32(std::f32::consts::PI)
            * self.radius
            * self.radius
            * self.radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sphere_unit() {
        let sphere = SphericalSurface::<f32>::unit();

        let p = sphere.evaluate(0.0, 0.0);
        assert!((p.x - 1.0).abs() < 1e-6);
        assert!(p.y.abs() < 1e-6);
        assert!(p.z.abs() < 1e-6);
    }

    #[test]
    fn test_sphere_normal() {
        let sphere = SphericalSurface::<f32>::unit();
        let normal = sphere.normal(0.0, 0.0);

        assert!((normal.x - 1.0).abs() < 1e-6);
        assert!(normal.y.abs() < 1e-6);
        assert!(normal.z.abs() < 1e-6);
    }

    #[test]
    fn test_sphere_area() {
        let sphere = SphericalSurface::<f32>::new(XYZ::new(0.0, 0.0, 0.0), 1.0);
        let area = sphere.area();

        assert!((area - 4.0 * std::f32::consts::PI).abs() < 1e-5);
    }

    #[test]
    fn test_sphere_project() {
        let sphere = SphericalSurface::<f32>::unit();
        let point = XYZ::new(2.0, 0.0, 0.0);

        let projected = sphere.project_point(point);
        assert!((projected.x - 1.0).abs() < 1e-6);
        assert!(projected.y.abs() < 1e-6);
        assert!(projected.z.abs() < 1e-6);
    }

    #[test]
    fn oriented_parameter_frame_round_trips_uv() {
        let sphere = SphericalSurface::<f32>::from_frame(
            XYZ::new(2.0, 3.0, 4.0),
            5.0,
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
        )
        .expect("正交局部球面标架应有效");
        let parameters = (0.7, -0.35);
        let point = sphere.evaluate(parameters.0, parameters.1);
        let projected = sphere.project_point_uv(point);
        assert!((projected.0 - parameters.0).abs() < 1.0e-6);
        assert!((projected.1 - parameters.1).abs() < 1.0e-6);
        let pole = sphere.evaluate(0.0, core::f32::consts::FRAC_PI_2);
        assert!((pole - XYZ::new(7.0, 3.0, 4.0)).length() < 1.0e-5);
    }

    #[test]
    fn refined_projection_does_not_worsen_large_coordinate_residual() {
        let sphere = SphericalSurface::<f32>::from_frame(
            XYZ::new(91.0, 7.0, 58.0),
            6.0,
            XYZ::new(0.31, 0.88, -0.36),
            XYZ::new(-0.42, 0.47, 0.77),
        )
        .expect("一般旋转局部球面标架应有效");
        let direction = XYZ::new(0.43, -0.19, 0.88).normalize();
        let point = sphere.center + direction * sphere.radius;
        let analytic = sphere.project_point_uv(point);
        let refined = sphere.project_point_uv_refined(point);
        let analytic_residual = (sphere.evaluate(analytic.0, analytic.1) - point).length();
        let refined_residual = (sphere.evaluate(refined.0, refined.1) - point).length();
        assert!(refined_residual <= analytic_residual);
    }
}
