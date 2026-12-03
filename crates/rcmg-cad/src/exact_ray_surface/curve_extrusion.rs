//! 任意有限母线拉伸面与射线的有界求交。

extern crate alloc;

use alloc::vec::Vec;
use core::f32::consts::TAU;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, tessellation::evaluate_curve};

use super::{
    ExactRay3, ExactRaySurfaceError, ExactRaySurfaceHit, ExactRaySurfaceOptions,
    sort_and_deduplicate,
};
use crate::exact_bounded_scalar_roots as root_search;

const MAX_SAMPLE_INTERVALS: usize = 8_192;

pub(super) fn intersect(
    ray: ExactRay3,
    profile: &CurveGeometry,
    direction: XYZ<f32>,
    options: ExactRaySurfaceOptions,
) -> Result<Vec<ExactRaySurfaceHit>, ExactRaySurfaceError> {
    let direction_length = direction.length();
    if !finite(direction) || direction_length <= options.geometric_tolerance {
        return Err(ExactRaySurfaceError::DegenerateSurface);
    }
    let parameters = root_search::curve_parameters(profile, MAX_SAMPLE_INTERVALS)
        .map_err(|()| ExactRaySurfaceError::RootIsolation)?;
    let scale = sampled_scale(profile, &parameters).max(direction_length).max(1.0);
    let value_tolerance = options
        .geometric_tolerance
        .max(options.root_value_tolerance * scale)
        .max(f32::EPSILON * scale * 64.0);
    let ruling = direction / direction_length;
    let transverse = ray.direction.cross(ruling);
    let transverse_length = transverse.length();
    if transverse_length <= options.geometric_tolerance.max(f32::EPSILON * 64.0) {
        return parallel_result(ray, profile, ruling, &parameters, value_tolerance, options);
    }

    let plane_normal = transverse / transverse_length;
    let roots = root_search::isolate_roots(
        &parameters,
        |parameter| (evaluate_curve(profile, parameter) - ray.origin).dot(plane_normal),
        value_tolerance,
        options.root_parameter_tolerance,
        options.max_root_iterations,
    )
    .map_err(|()| ExactRaySurfaceError::RootIsolation)?;
    let denominator = ray.direction.cross(direction).dot(ray.direction.cross(direction));
    let (minimum, maximum) = profile_range(profile)?;
    let mut hits = Vec::with_capacity(roots.len());
    for u in roots {
        let profile_point = evaluate_curve(profile, u);
        let offset = profile_point - ray.origin;
        let cross = ray.direction.cross(direction);
        let parameter = offset.cross(direction).dot(cross) / denominator;
        let v = offset.cross(ray.direction).dot(cross) / denominator;
        let point = ray.at(parameter);
        let residual = (point - (profile_point + direction * v)).length();
        if !parameter.is_finite() || !v.is_finite() || residual > value_tolerance * 4.0 {
            return Err(ExactRaySurfaceError::RootIsolation);
        }
        let normal = profile_normal(
            profile,
            direction,
            u,
            (minimum, maximum),
            options.root_parameter_tolerance,
            value_tolerance,
        )?;
        hits.push(ExactRaySurfaceHit {
            parameter,
            point,
            uv: [u, v],
            normal,
        });
    }
    sort_and_deduplicate(&mut hits, options.root_parameter_tolerance);
    Ok(hits)
}

pub(super) fn profile_period(profile: &CurveGeometry) -> f32 {
    match profile {
        CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. } => TAU,
        _ => 0.0,
    }
}

fn parallel_result(
    ray: ExactRay3,
    profile: &CurveGeometry,
    ruling: XYZ<f32>,
    parameters: &[f32],
    tolerance: f32,
    options: ExactRaySurfaceOptions,
) -> Result<Vec<ExactRaySurfaceHit>, ExactRaySurfaceError> {
    let minimum_distance = root_search::sampled_minimum(
        parameters,
        |parameter| {
            (evaluate_curve(profile, parameter) - ray.origin)
                .cross(ruling)
                .length()
        },
        options.max_root_iterations,
    )
    .map_err(|()| ExactRaySurfaceError::RootIsolation)?;
    if minimum_distance <= tolerance {
        Err(ExactRaySurfaceError::CoincidentRay)
    } else {
        Ok(Vec::new())
    }
}

fn profile_normal(
    profile: &CurveGeometry,
    direction: XYZ<f32>,
    parameter: f32,
    range: (f32, f32),
    parameter_tolerance: f32,
    geometric_tolerance: f32,
) -> Result<XYZ<f32>, ExactRaySurfaceError> {
    let width = range.1 - range.0;
    let step = (width * 1.0e-4)
        .max(parameter_tolerance * 4.0)
        .min(width * 0.25);
    let before = (parameter - step).max(range.0);
    let after = (parameter + step).min(range.1);
    if after - before <= parameter_tolerance * 0.5 {
        return Err(ExactRaySurfaceError::DegenerateSurface);
    }
    let tangent = (evaluate_curve(profile, after) - evaluate_curve(profile, before))
        / (after - before);
    let normal = tangent.cross(direction);
    let length = normal.length();
    if !length.is_finite() || length <= geometric_tolerance {
        return Err(ExactRaySurfaceError::DegenerateSurface);
    }
    Ok(normal / length)
}

fn profile_range(profile: &CurveGeometry) -> Result<(f32, f32), ExactRaySurfaceError> {
    let range = match profile {
        CurveGeometry::Nurbs(curve) => curve.parameter_range(),
        CurveGeometry::Line { .. } => (0.0, 1.0),
        CurveGeometry::Arc { start_angle, end_angle, .. }
        | CurveGeometry::CircularArc { start_angle, end_angle, .. } => {
            (*start_angle, *end_angle)
        }
        CurveGeometry::SweepRail { law, .. } => law.path_parameter_range,
        CurveGeometry::LoftRail { .. } => (0.0, 1.0),
    };
    if !range.0.is_finite() || !range.1.is_finite() || range.0 == range.1 {
        return Err(ExactRaySurfaceError::DegenerateSurface);
    }
    Ok((range.0.min(range.1), range.0.max(range.1)))
}

fn sampled_scale(profile: &CurveGeometry, parameters: &[f32]) -> f32 {
    parameters
        .iter()
        .step_by((parameters.len() / 32).max(1))
        .map(|parameter| evaluate_curve(profile, *parameter).length())
        .fold(0.0_f32, f32::max)
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
