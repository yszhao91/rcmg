//! 任意母线拉伸面的参数反求。

use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, evaluate_curve};

use crate::{
    ExactSurfaceParameterError,
    exact_bounded_scalar_roots::{curve_parameters, sampled_arg_minimum},
};

pub(crate) fn project(
    profile: &CurveGeometry,
    direction: XYZ<f32>,
    point: XYZ<f32>,
    tolerance: f32,
) -> Result<([f32; 2], XYZ<f32>), ExactSurfaceParameterError> {
    let direction_squared = direction.dot(direction);
    if !direction_squared.is_finite() || direction_squared <= tolerance * tolerance {
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    if let CurveGeometry::Line { start, end } = profile {
        return project_line(*start, *end, direction, point, tolerance);
    }
    let range = parameter_range(profile).ok_or(ExactSurfaceParameterError::UnsupportedSurface)?;
    let axis = direction / direction_squared.sqrt();
    let target = reject(point, axis);
    // 投影必须尊重 NURBS knot span：全局均匀采样会漏掉齿形等窄局部极小值。
    let parameters = curve_parameters(profile, 32_768)
        .map_err(|_| ExactSurfaceParameterError::ParameterSingularity)?;
    let (parameter, _) = sampled_arg_minimum(
        &parameters,
        |candidate| residual_squared(profile, axis, target, candidate),
        48,
    )
    .map_err(|_| ExactSurfaceParameterError::ParameterSingularity)?;
    let base = evaluate_curve(profile, parameter);
    let residual = (reject(base, axis) - target).length();
    let coordinate_scale = point.length().max(base.length()).max(1.0);
    let effective_tolerance = tolerance.max(coordinate_scale * f32::EPSILON * 16.0);
    if residual > effective_tolerance {
        if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
            let profile_kind = match profile {
                CurveGeometry::Nurbs(_) => "nurbs",
                CurveGeometry::Line { .. } => "line",
                CurveGeometry::Arc { .. } => "arc",
                CurveGeometry::CircularArc { .. } => "circular-arc",
                CurveGeometry::SweepRail { .. } => "sweep-rail",
                CurveGeometry::LoftRail { .. } => "loft-rail",
            };
            eprintln!(
                "RCMG curve-extrusion projection residual: profile={profile_kind}, parameter={parameter:.9e}, range={range:?}, residual={residual:.9e}, tolerance={effective_tolerance:.9e}, candidates={}, point={point:?}, base={base:?}",
                parameters.len()
            );
        }
        return Err(ExactSurfaceParameterError::ParameterSingularity);
    }
    let v = (point - base).dot(direction) / direction_squared;
    let tangent = derivative(profile, parameter, range);
    let normal = tangent.cross(direction);
    let normal_length = normal.length();
    if !normal_length.is_finite() || normal_length <= effective_tolerance {
        if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
            eprintln!(
                "RCMG curve-extrusion normal degeneracy: parameter={parameter:.9e}, range={range:?}, tangent={tangent:?}, direction={direction:?}, normal_length={normal_length:.9e}, tolerance={effective_tolerance:.9e}, point={point:?}, base={base:?}"
            );
        }
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    Ok(([parameter, v], normal / normal_length))
}

/// 直线拉伸面的支撑是无限平面，参数反解必须允许超出有限边界的 `u/v`，
/// 再由面修剪域完成 Inside/Outside 分类。
fn project_line(
    start: XYZ<f32>,
    end: XYZ<f32>,
    direction: XYZ<f32>,
    point: XYZ<f32>,
    tolerance: f32,
) -> Result<([f32; 2], XYZ<f32>), ExactSurfaceParameterError> {
    let profile_direction = end - start;
    let profile_squared = profile_direction.dot(profile_direction);
    let extrusion_squared = direction.dot(direction);
    let mixed = profile_direction.dot(direction);
    let determinant = profile_squared * extrusion_squared - mixed * mixed;
    let scale = (profile_squared * extrusion_squared).max(1.0);
    if !determinant.is_finite() || determinant <= tolerance * tolerance * scale {
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    let delta = point - start;
    let profile_rhs = delta.dot(profile_direction);
    let extrusion_rhs = delta.dot(direction);
    let u = (profile_rhs * extrusion_squared - extrusion_rhs * mixed) / determinant;
    let v = (extrusion_rhs * profile_squared - profile_rhs * mixed) / determinant;
    let projected = start + profile_direction * u + direction * v;
    let coordinate_scale = point.length().max(projected.length()).max(1.0);
    let effective_tolerance = tolerance.max(coordinate_scale * f32::EPSILON * 16.0);
    if (projected - point).length() > effective_tolerance {
        return Err(ExactSurfaceParameterError::ParameterSingularity);
    }
    let normal = profile_direction.cross(direction);
    let normal_length = normal.length();
    if !normal_length.is_finite() || normal_length <= effective_tolerance {
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    Ok(([u, v], normal / normal_length))
}

fn residual_squared(
    profile: &CurveGeometry,
    axis: XYZ<f32>,
    target: XYZ<f32>,
    parameter: f32,
) -> f32 {
    (reject(evaluate_curve(profile, parameter), axis) - target).length_squared()
}

fn reject(point: XYZ<f32>, axis: XYZ<f32>) -> XYZ<f32> {
    point - axis * point.dot(axis)
}

fn derivative(profile: &CurveGeometry, parameter: f32, range: (f32, f32)) -> XYZ<f32> {
    if let CurveGeometry::Nurbs(curve) = profile {
        return curve.regular_tangent_derivative(parameter);
    }
    let span = (range.1 - range.0).abs();
    let h = (span * 1.0e-4).max(1.0e-6);
    let lower = (parameter - h).max(range.0.min(range.1));
    let upper = (parameter + h).min(range.0.max(range.1));
    let denominator = upper - lower;
    if denominator <= f32::EPSILON {
        return XYZ::ZERO;
    }
    (evaluate_curve(profile, upper) - evaluate_curve(profile, lower)) / denominator
}

pub(crate) fn parameter_range(profile: &CurveGeometry) -> Option<(f32, f32)> {
    let range = match profile {
        CurveGeometry::Nurbs(curve) => curve.parameter_range(),
        CurveGeometry::Line { .. } => (0.0, 1.0),
        CurveGeometry::Arc {
            start_angle,
            end_angle,
            ..
        }
        | CurveGeometry::CircularArc {
            start_angle,
            end_angle,
            ..
        } => (*start_angle, *end_angle),
        CurveGeometry::SweepRail { law, .. } => law.path_parameter_range,
        CurveGeometry::LoftRail { .. } => (0.0, 1.0),
    };
    (range.0.is_finite() && range.1.is_finite() && range.0 != range.1).then_some(range)
}
