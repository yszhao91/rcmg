//! 单顶点圆角轮廓构造。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::blend::{
    ContinuousBlendBoundary, append_continuous_blend, append_rolling_ball, append_variable_radius,
};
use super::math::{VECTOR_EPSILON, dot, is_finite, length};
use super::model::{FilletError, FilletParams, FilletType};

/// 在两条相邻边之间构造离散圆角轮廓。
pub fn fillet_edge(
    first: XYZ<f32>,
    corner: XYZ<f32>,
    second: XYZ<f32>,
    params: &FilletParams,
) -> Result<Vec<XYZ<f32>>, FilletError> {
    params.validate()?;
    if params.fillet_type == FilletType::ConstantRadius {
        return constant_profile(first, corner, second, params.radius, params.segments);
    }
    if params.fillet_type == FilletType::VariableRadius {
        let start = params.start_radius.unwrap_or(params.radius);
        let end = params.end_radius.unwrap_or(params.radius * 0.5);
        if start == end {
            return constant_profile(first, corner, second, start, params.segments);
        }
    }
    if !is_finite(first) || !is_finite(corner) || !is_finite(second) {
        return Err(FilletError::InvalidGeometry);
    }

    let first_edge = first - corner;
    let second_edge = second - corner;
    let first_length = length(first_edge);
    let second_length = length(second_edge);
    if first_length <= VECTOR_EPSILON || second_length <= VECTOR_EPSILON {
        return Err(FilletError::InvalidGeometry);
    }

    let first_direction = first_edge * (1.0 / first_length);
    let second_direction = second_edge * (1.0 / second_length);
    let angle = dot(first_direction, second_direction)
        .clamp(-1.0, 1.0)
        .acos();
    if angle <= VECTOR_EPSILON || (core::f32::consts::PI - angle).abs() <= VECTOR_EPSILON {
        return Ok(vec![first, corner, second]);
    }

    let tangent_distance = params.radius / (angle * 0.5).tan();
    if !tangent_distance.is_finite()
        || tangent_distance > first_length
        || tangent_distance > second_length
    {
        return Err(FilletError::RadiusTooLarge);
    }

    let start = corner + first_direction * tangent_distance;
    let end = corner + second_direction * tangent_distance;
    let mut output = Vec::with_capacity(params.segments + 3);
    output.push(first);

    match params.fillet_type {
        FilletType::ConstantRadius => unreachable!("恒半径已由入口交给公共核"),
        FilletType::Chamfer => {
            output.push(start);
            output.push(end);
        }
        FilletType::VariableRadius => append_variable_radius(
            super::blend::VariableRadiusBlendRequest {
                corner,
                first_direction,
                second_direction,
                angle,
                start_radius: params.start_radius.unwrap_or(params.radius),
                end_radius: params.end_radius.unwrap_or(params.radius * 0.5),
                segments: params.segments,
            },
            &mut output,
        ),
        FilletType::RollingBall => append_rolling_ball(
            corner,
            first_direction,
            second_direction,
            angle,
            params.radius,
            params.segments,
            &mut output,
        ),
        FilletType::BlendSurface => append_continuous_blend(
            ContinuousBlendBoundary {
                corner,
                first_direction,
                second_direction,
                start,
                end,
                continuity: params.continuity,
            },
            params.segments,
            &mut output,
        ),
    }

    output.push(second);
    Ok(output)
}

// CAD 只包装邻边端点和领域错误，不保留第二套恒半径圆心/插值算法。
fn constant_profile(
    first: XYZ<f32>,
    corner: XYZ<f32>,
    second: XYZ<f32>,
    radius: f32,
    segments: usize,
) -> Result<Vec<XYZ<f32>>, FilletError> {
    use rcmg_curve::fillet::{FilletError as CurveError, constant_fillet};
    let map_error = |error| match error {
        CurveError::InvalidRadius => FilletError::InvalidRadius,
        CurveError::RadiusTooLarge => FilletError::RadiusTooLarge,
        _ => FilletError::InvalidGeometry,
    };
    let Some(fillet) = constant_fillet(first, corner, second, radius).map_err(map_error)? else {
        return Ok(vec![first, corner, second]);
    };
    let samples = fillet.sample(segments).map_err(map_error)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(samples.len() + 2)
        .map_err(|_| FilletError::InvalidGeometry)?;
    output.push(first);
    output.extend(samples);
    output.push(second);
    Ok(output)
}
