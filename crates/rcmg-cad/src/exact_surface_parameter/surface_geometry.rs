//! 通用曲面几何的参数反求与周期契约。

use super::*;

/// 判断曲面是否具有可供交线、修剪与交换模块共同使用的权威参数化。
pub fn supports_surface_parameterization(surface: &SurfaceGeometry) -> bool {
    match surface {
        SurfaceGeometry::Offset { base, .. } => supports_surface_parameterization(base),
        SurfaceGeometry::Nurbs(_) | SurfaceGeometry::CurveExtrusion { .. } => true,
        _ => ExactAnalyticSurface::from_geometry(surface).is_some(),
    }
}

/// 返回 U、V 两个参数方向的周期；非周期方向为零。
pub fn surface_parameter_periods(surface: &SurfaceGeometry) -> [f32; 2] {
    match surface {
        SurfaceGeometry::Offset { base, .. } => surface_parameter_periods(base),
        SurfaceGeometry::Torus(_) => [core::f32::consts::TAU; 2],
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. },
            ..
        } => [core::f32::consts::TAU, 0.0],
        _ => ExactAnalyticSurface::from_geometry(surface)
            .map_or([0.0, 0.0], |value| [value.u_period(), 0.0]),
    }
}

/// 将周期参数调整到离参考参数最近的等价分支。
pub fn unwrap_surface_parameters(
    surface: &SurfaceGeometry,
    mut value: [f32; 2],
    reference: [f32; 2],
) -> [f32; 2] {
    for (axis, period) in surface_parameter_periods(surface).into_iter().enumerate() {
        value[axis] = crate::exact_parameter_geometry::unwrap_periodic_near(
            value[axis],
            reference[axis],
            period,
        );
    }
    value
}

pub(super) fn project_offset_geometry(
    surface: &SurfaceGeometry,
    base: &SurfaceGeometry,
    point: XYZ<f32>,
    tolerance: f32,
) -> Result<([f32; 2], XYZ<f32>), ExactSurfaceParameterError> {
    let (mut uv, _) = ExactAnalyticSurface::project_geometry(base, point, tolerance)?;
    let options = ExactSurfaceDifferentialOptions::default();
    for _ in 0..32 {
        let frame = evaluate_surface_differential(surface, uv, options)
            .map_err(|_| ExactSurfaceParameterError::SurfaceEvaluation)?;
        let residual = frame.point - point;
        if residual.length() <= projection_limit(point, tolerance) {
            return Ok((uv, frame.normal));
        }
        let a00 = frame.derivative_u.dot(frame.derivative_u);
        let a01 = frame.derivative_u.dot(frame.derivative_v);
        let a11 = frame.derivative_v.dot(frame.derivative_v);
        let determinant = a00 * a11 - a01 * a01;
        if !determinant.is_finite() || determinant.abs() <= options.singular_tolerance {
            return Err(ExactSurfaceParameterError::DegenerateAxis);
        }
        let b0 = frame.derivative_u.dot(residual);
        let b1 = frame.derivative_v.dot(residual);
        uv[0] -= (a11 * b0 - a01 * b1) / determinant;
        uv[1] -= (a00 * b1 - a01 * b0) / determinant;
        if !uv[0].is_finite() || !uv[1].is_finite() {
            return Err(ExactSurfaceParameterError::ProjectionDidNotConverge);
        }
    }
    let frame = evaluate_surface_differential(surface, uv, options)
        .map_err(|_| ExactSurfaceParameterError::SurfaceEvaluation)?;
    certify_projection(point, frame.point, tolerance)?;
    Ok((uv, frame.normal))
}

pub(super) fn certify_projection(
    source: XYZ<f32>,
    projected: XYZ<f32>,
    tolerance: f32,
) -> Result<(), ExactSurfaceParameterError> {
    if (source - projected).length() <= projection_limit(source, tolerance) {
        Ok(())
    } else {
        Err(ExactSurfaceParameterError::ProjectionDidNotConverge)
    }
}

fn projection_limit(point: XYZ<f32>, tolerance: f32) -> f32 {
    tolerance.max(f32::EPSILON * point.length().max(1.0) * 64.0)
}
