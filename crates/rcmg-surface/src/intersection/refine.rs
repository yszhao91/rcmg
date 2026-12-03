//! 孤立横截交点：同时修正曲面 UV 与曲线/射线参数，复核真实三维残差。
use super::{CurveSurfaceIntersection, IntersectionError as Error, Surface, numeric as n};
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::Curve;

/// 从原生 `(u,v,t)` 种子精化一个曲线/曲面交点。
///
/// 这是局部迭代，不保证发现全部交点；相切/重合的欠秩情形明确返回错误。
pub fn refine_curve_surface_intersection<T: FloatScalar>(
    curve: &dyn Curve<T>,
    surface: &dyn Surface<T>,
    seed: (T, T, T),
    tolerance: T,
    max_iterations: usize,
) -> Result<CurveSurfaceIntersection<T>, Error> {
    let range = curve.parameter_range();
    if !n::valid_range(range) {
        return Err(Error::InvalidInput);
    }
    refine(
        surface,
        [seed.0, seed.1, seed.2],
        Some(range),
        tolerance,
        max_iterations,
        |t| (curve.evaluate(t), curve.derivative(t)),
    )
}

/// 从曲面 UV 种子精化一个前向射线交点，t 保持 `origin + direction*t` 合同。
/// 方向无需归一化；零方向非法。未收敛不能用作“没有命中”的几何证明。
pub fn refine_ray_surface_intersection<T: FloatScalar>(
    origin: XYZ<T>,
    direction: XYZ<T>,
    surface: &dyn Surface<T>,
    seed: (T, T),
    tolerance: T,
    max_iterations: usize,
) -> Result<CurveSurfaceIntersection<T>, Error> {
    let length = n::norm(direction)?;
    if !n::vector(origin) || length == T::zero() {
        return Err(Error::InvalidInput);
    }
    let (u, v) = surface.parameter_range();
    if !n::valid_range(u) || !n::valid_range(v) {
        return Err(Error::InvalidInput);
    }
    if !n::inside(seed.0, u) || !n::inside(seed.1, v) {
        return Err(Error::OutsideDomain);
    }
    let point = surface.evaluate(seed.0, seed.1);
    if !n::vector(point) {
        return Err(Error::NonFinite);
    }
    let t = ((point - origin).dot(direction / length) / length).max(T::zero());
    refine(
        surface,
        [seed.0, seed.1, t],
        None,
        tolerance,
        max_iterations,
        |t| (origin + direction * t, direction),
    )
}

fn refine<T: FloatScalar>(
    surface: &dyn Surface<T>,
    mut x: [T; 3],
    range: Option<(T, T)>,
    tolerance: T,
    iterations: usize,
    curve: impl Fn(T) -> (XYZ<T>, XYZ<T>),
) -> Result<CurveSurfaceIntersection<T>, Error> {
    n::tolerance(tolerance, iterations)?;
    let (ur, vr) = surface.parameter_range();
    if !n::valid_range(ur) || !n::valid_range(vr) {
        return Err(Error::InvalidInput);
    }
    if !n::inside(x[0], ur)
        || !n::inside(x[1], vr)
        || !n::finite(x[2])
        || range.map_or(x[2] < T::zero(), |r| !n::inside(x[2], r))
    {
        return Err(Error::OutsideDomain);
    }
    for iteration in 0..=iterations {
        let (point, derivative) = curve(x[2]);
        let p = surface.evaluate(x[0], x[1]);
        let residual = point - p;
        let error = n::norm(residual)?;
        let columns = [
            surface.derivative_u(x[0], x[1]),
            surface.derivative_v(x[0], x[1]),
            derivative * (T::zero() - T::one()),
        ];
        if columns.iter().any(|p| !n::vector(*p)) {
            return Err(Error::NonFinite);
        }
        let delta = n::solve(n::columns(&columns), &[residual.x, residual.y, residual.z])?;
        // 恰落在曲面上仍必须验证横截资格；共面/相切不能冒充孤立交点。
        if error <= tolerance {
            return Ok(CurveSurfaceIntersection {
                point,
                curve_param: x[2],
                surface_param: (x[0], x[1]),
            });
        }
        if iteration == iterations {
            break;
        }
        let mut scale = T::one();
        let mut accepted = None;
        for _ in 0..16 {
            let mut candidate = [
                x[0] + scale * delta[0],
                x[1] + scale * delta[1],
                x[2] + scale * delta[2],
            ];
            if candidate.iter().any(|v| !n::finite(*v)) {
                return Err(Error::NonFinite);
            }
            candidate[0] = candidate[0].clamp(ur.0, ur.1);
            candidate[1] = candidate[1].clamp(vr.0, vr.1);
            candidate[2] = range.map_or(candidate[2].max(T::zero()), |r| {
                candidate[2].clamp(r.0, r.1)
            });
            let next = curve(candidate[2]).0 - surface.evaluate(candidate[0], candidate[1]);
            if n::norm(next)? < error {
                accepted = Some(candidate);
                break;
            }
            scale = scale * T::from_f32(0.5);
        }
        x = accepted.ok_or(Error::NoConvergence)?;
    }
    Err(Error::NoConvergence)
}
