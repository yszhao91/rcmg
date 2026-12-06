//! 曲面隐式校正、域判定及局部误差；统一复用原校正器。
use super::{ExactSurfaceIntersectionTraceError, ExactSurfaceIntersectionTraceOptions};
use crate::{ExactAnalyticSurface, ExactSurfaceImplicitError, sample_analytic_surface_implicit};
use rcmg_core::XYZ;
use rcmg_topo::{ParameterFaceLocation, TessellatedParameterFace};

pub(super) fn correct(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    predictor: XYZ<f32>,
    plane_normal: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
    constrain_plane: bool,
) -> Result<XYZ<f32>, ExactSurfaceIntersectionTraceError> {
    let mut point = predictor;
    for iteration in 0..=options.correction_iterations {
        let a = implicit(first, point, options)?;
        let b = implicit(second, point, options)?;
        let plane = if constrain_plane {
            (point - predictor).dot(plane_normal)
        } else {
            0.0
        };
        if a.value.abs() / a.gradient.length() <= options.geometric_tolerance
            && b.value.abs() / b.gradient.length() <= options.geometric_tolerance
            && plane.abs() <= options.geometric_tolerance
            && (!constrain_plane || iteration > 0)
        {
            return Ok(point);
        }
        // 每个预测步至少执行一次原Newton校正，避免在宽于种子去重距离的
        // 舍入误差预算内持续向切线外漂移；最后允许的一步完成后仍须检查结果。
        if iteration == options.correction_iterations {
            break;
        }
        let normal = if constrain_plane {
            plane_normal
        } else {
            let crossing = a.gradient.cross(b.gradient);
            if crossing.length() <= options.singular_tolerance {
                return Err(ExactSurfaceIntersectionTraceError::Singular(
                    ExactSurfaceImplicitError::SingularGradient,
                ));
            }
            crossing.normalize()
        };
        let determinant = a.gradient.dot(b.gradient.cross(normal));
        if determinant.abs() <= options.singular_tolerance {
            return Err(ExactSurfaceIntersectionTraceError::Singular(
                ExactSurfaceImplicitError::SingularGradient,
            ));
        }
        point += (b.gradient.cross(normal) * -a.value
            + normal.cross(a.gradient) * -b.value
            + a.gradient.cross(b.gradient) * -plane)
            / determinant;
    }
    Err(ExactSurfaceIntersectionTraceError::CorrectionNotConverged)
}

#[cfg(test)]
#[path = "geometry/tests.rs"]
mod tests;

pub(super) fn tangent(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    point: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<XYZ<f32>, ExactSurfaceIntersectionTraceError> {
    let value = implicit(first, point, options)?
        .gradient
        .cross(implicit(second, point, options)?.gradient);
    if value.length() <= options.singular_tolerance {
        Err(ExactSurfaceIntersectionTraceError::Singular(
            ExactSurfaceImplicitError::SingularGradient,
        ))
    } else {
        Ok(value.normalize())
    }
}

fn implicit(
    surface: ExactAnalyticSurface,
    point: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<crate::ExactSurfaceImplicitSample, ExactSurfaceIntersectionTraceError> {
    sample_analytic_surface_implicit(surface, point, options.singular_tolerance)
        .map_err(ExactSurfaceIntersectionTraceError::Singular)
}

pub(super) fn inside(
    surface: ExactAnalyticSurface,
    domain: &TessellatedParameterFace,
    point: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<bool, ExactSurfaceIntersectionTraceError> {
    let uv = surface
        .project(point, options.singular_tolerance)
        .map_err(|_| ExactSurfaceIntersectionTraceError::InvalidInput)?;
    Ok(domain.classify_periodic(uv, surface.u_period()) != ParameterFaceLocation::Outside)
}

pub(super) fn segment_error(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    start: XYZ<f32>,
    end: XYZ<f32>,
    start_tangent: XYZ<f32>,
    end_tangent: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<f32, ExactSurfaceIntersectionTraceError> {
    let length = (end - start).length() / 3.0;
    let controls = [
        start,
        start + start_tangent * length,
        end - end_tangent * length,
        end,
    ];
    let mut maximum: f32 = 0.0;
    for parameter in [0.25_f32, 0.5, 0.75] {
        let point = bezier(controls, parameter);
        for surface in [first, second] {
            let uv = surface
                .project(point, options.singular_tolerance)
                .map_err(|_| ExactSurfaceIntersectionTraceError::InvalidInput)?;
            maximum = maximum.max((surface.evaluate(uv) - point).length());
        }
    }
    Ok(maximum)
}

fn bezier(points: [XYZ<f32>; 4], parameter: f32) -> XYZ<f32> {
    let inverse = 1.0 - parameter;
    points[0] * inverse.powi(3)
        + points[1] * (3.0 * inverse * inverse * parameter)
        + points[2] * (3.0 * inverse * parameter * parameter)
        + points[3] * parameter.powi(3)
}

pub(super) fn aligned(value: XYZ<f32>, reference: XYZ<f32>) -> XYZ<f32> {
    if value.dot(reference) < 0.0 {
        -value
    } else {
        value
    }
}
