//! 有理三角 Bezier 曲面的约束参数投影。

use rcmg_core::XYZ;

use super::{RationalTriangularBezierSurface, TriangularBezierError, finite};

/// 三角参数域投影的数值门限。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangularSurfaceProjectionOptions {
    /// 参数步长收敛门限；实际判断不会低于当前参数的 `f32` 数值下限。
    pub parameter_tolerance: f32,
    /// 切平面梯度收敛门限。
    pub gradient_tolerance: f32,
    /// 每个初值的最大 Gauss-Newton 迭代次数。
    pub maximum_iterations: usize,
}

impl Default for TriangularSurfaceProjectionOptions {
    fn default() -> Self {
        Self {
            parameter_tolerance: 1.0e-7,
            gradient_tolerance: 1.0e-6,
            maximum_iterations: 32,
        }
    }
}

/// 点到三角曲面的最近参数候选。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangularSurfaceProjection {
    /// 三角域内的 `(u,v)` 参数。
    pub parameters: [f32; 2],
    /// 曲面上的投影点。
    pub point: XYZ<f32>,
    /// 输入点到投影点的欧氏距离。
    pub distance: f32,
    /// 最优初值实际使用的迭代次数。
    pub iterations: usize,
    /// 参数步长或约束梯度是否达到收敛门限。
    pub converged: bool,
}

impl RationalTriangularBezierSurface {
    /// 使用多初值约束 Gauss-Newton 将三维点投影到闭三角参数域。
    pub fn project_point(
        &self,
        point: XYZ<f32>,
        options: TriangularSurfaceProjectionOptions,
    ) -> Result<TriangularSurfaceProjection, TriangularBezierError> {
        validate(point, options)?;
        let seeds = [
            [1.0 / 3.0, 1.0 / 3.0],
            [0.0, 0.0],
            [1.0, 0.0],
            [0.0, 1.0],
            [0.5, 0.0],
            [0.0, 0.5],
            [0.5, 0.5],
        ];
        let mut best = optimize(self, point, seeds[0], options)?;
        for seed in seeds.into_iter().skip(1) {
            let candidate = optimize(self, point, seed, options)?;
            if candidate.distance < best.distance {
                best = candidate;
            }
        }
        Ok(best)
    }
}

fn optimize(
    surface: &RationalTriangularBezierSurface,
    target: XYZ<f32>,
    seed: [f32; 2],
    options: TriangularSurfaceProjectionOptions,
) -> Result<TriangularSurfaceProjection, TriangularBezierError> {
    let mut parameters = seed;
    let mut jet = surface.evaluate_jet(parameters[0], parameters[1])?;
    let mut distance = (jet.point - target).length();
    let mut converged = false;
    let mut iterations = 0;
    for iteration in 0..options.maximum_iterations {
        iterations = iteration + 1;
        let residual = target - jet.point;
        let right_u = residual.dot(jet.derivative_u);
        let right_v = residual.dot(jet.derivative_v);
        let uu = jet.derivative_u.dot(jet.derivative_u);
        let uv = jet.derivative_u.dot(jet.derivative_v);
        let vv = jet.derivative_v.dot(jet.derivative_v);
        let gradient_norm = (right_u * right_u + right_v * right_v).sqrt();
        // 绝对梯度会随法向距离和切向基长度放大浮点正交误差。使用无量纲
        // 梯度判断，保证同一几何在不同模型尺度和查询距离下语义一致。
        let gradient_scale = (residual.length() * (uu + vv).sqrt()).max(1.0);
        if gradient_norm <= options.gradient_tolerance * gradient_scale {
            converged = true;
            break;
        }
        let determinant = uu * vv - uv * uv;
        if !determinant.is_finite() || determinant.abs() <= f32::EPSILON {
            break;
        }
        let delta = [
            (right_u * vv - right_v * uv) / determinant,
            (right_v * uu - right_u * uv) / determinant,
        ];
        let delta_norm = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
        let numerical_parameter_floor =
            f32::EPSILON * 8.0 * (1.0 + parameters[0].abs() + parameters[1].abs());
        if delta_norm <= options.parameter_tolerance.max(numerical_parameter_floor) {
            converged = true;
            break;
        }
        let mut scale = 1.0_f32;
        let mut accepted = None;
        for _ in 0..8 {
            let candidate = project_to_domain([
                parameters[0] + delta[0] * scale,
                parameters[1] + delta[1] * scale,
            ]);
            let candidate_jet = surface.evaluate_jet(candidate[0], candidate[1])?;
            let candidate_distance = (candidate_jet.point - target).length();
            if candidate_distance < distance {
                accepted = Some((candidate, candidate_jet, candidate_distance));
                break;
            }
            scale *= 0.5;
        }
        let Some((candidate, candidate_jet, candidate_distance)) = accepted else {
            break;
        };
        let parameter_step = ((candidate[0] - parameters[0]).powi(2)
            + (candidate[1] - parameters[1]).powi(2))
        .sqrt();
        parameters = candidate;
        jet = candidate_jet;
        distance = candidate_distance;
        if parameter_step <= options.parameter_tolerance {
            converged = true;
            break;
        }
    }
    Ok(TriangularSurfaceProjection {
        parameters,
        point: jet.point,
        distance,
        iterations,
        converged,
    })
}

fn project_to_domain(value: [f32; 2]) -> [f32; 2] {
    if value[0] >= 0.0 && value[1] >= 0.0 && value[0] + value[1] <= 1.0 {
        return value;
    }
    let candidates = [
        [0.0, value[1].clamp(0.0, 1.0)],
        [value[0].clamp(0.0, 1.0), 0.0],
        {
            let u = ((value[0] - value[1] + 1.0) * 0.5).clamp(0.0, 1.0);
            [u, 1.0 - u]
        },
    ];
    candidates
        .into_iter()
        .min_by(|first, second| {
            squared_distance(*first, value).total_cmp(&squared_distance(*second, value))
        })
        .expect("三角域始终存在三条边界候选")
}

fn squared_distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    (first[0] - second[0]).powi(2) + (first[1] - second[1]).powi(2)
}

fn validate(
    point: XYZ<f32>,
    options: TriangularSurfaceProjectionOptions,
) -> Result<(), TriangularBezierError> {
    if !finite(point) {
        return Err(TriangularBezierError::NonFiniteData);
    }
    if !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || !options.gradient_tolerance.is_finite()
        || options.gradient_tolerance <= 0.0
        || options.maximum_iterations == 0
    {
        return Err(TriangularBezierError::InvalidProjectionOptions);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rotated_triangle() -> RationalTriangularBezierSurface {
        let origin = XYZ::new(13.0, -7.0, 21.0);
        let u = XYZ::new(1.0, 2.0, 3.0).normalize();
        let v = XYZ::new(-2.0, 1.0, 0.0).normalize();
        RationalTriangularBezierSurface::polynomial(
            1,
            alloc::vec![origin, origin + v * 8.0, origin + u * 11.0],
        )
        .expect("旋转一次三角曲面应有效")
    }

    #[test]
    fn projection_is_rigid_transform_invariant() {
        let surface = rotated_triangle();
        let expected = [0.24, 0.31];
        let jet = surface
            .evaluate_jet(expected[0], expected[1])
            .expect("内部点应可求值");
        let target = jet.point + jet.normal * 4.0;
        let projection = surface
            .project_point(target, TriangularSurfaceProjectionOptions::default())
            .expect("旋转曲面应可投影");
        assert!(projection.converged);
        assert!((projection.parameters[0] - expected[0]).abs() < 1.0e-5);
        assert!((projection.parameters[1] - expected[1]).abs() < 1.0e-5);
        assert!((projection.point - jet.point).length() < 1.0e-5);
        assert!((projection.distance - 4.0).abs() < 1.0e-5);
    }

    #[test]
    fn outside_projection_stays_in_closed_triangle_domain() {
        let surface = rotated_triangle();
        let target = surface.control_points()[1] * 1.5 - surface.control_points()[0] * 0.5;
        let projection = surface
            .project_point(target, TriangularSurfaceProjectionOptions::default())
            .expect("域外点应约束投影到三角边界");
        let [u, v] = projection.parameters;
        assert!(u >= 0.0 && v >= 0.0 && u + v <= 1.0 + 1.0e-6);
    }
}
