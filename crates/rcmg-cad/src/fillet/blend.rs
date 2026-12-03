//! 滚球、变半径与高阶连续过渡轮廓。

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::math::{cross, normalize, rotate_around_axis};

/// 高阶连续混合的两端几何边界条件。
#[derive(Debug, Clone, Copy)]
pub(super) struct ContinuousBlendBoundary {
    pub corner: XYZ<f32>,
    pub first_direction: XYZ<f32>,
    pub second_direction: XYZ<f32>,
    pub start: XYZ<f32>,
    pub end: XYZ<f32>,
    pub continuity: u8,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct VariableRadiusBlendRequest {
    pub corner: XYZ<f32>,
    pub first_direction: XYZ<f32>,
    pub second_direction: XYZ<f32>,
    pub angle: f32,
    pub start_radius: f32,
    pub end_radius: f32,
    pub segments: usize,
}

pub(super) fn append_variable_radius(
    request: VariableRadiusBlendRequest,
    output: &mut Vec<XYZ<f32>>,
) {
    let half_tangent = (request.angle * 0.5).tan();
    let axis = normalize(cross(request.first_direction, request.second_direction));
    for index in 0..=request.segments {
        let parameter = index as f32 / request.segments as f32;
        let radius = request.start_radius
            + (request.end_radius - request.start_radius) * parameter;
        let direction = rotate_around_axis(
            request.first_direction,
            axis,
            request.angle * parameter,
        );
        output.push(request.corner + direction * (radius / half_tangent));
    }
}

pub(super) fn append_rolling_ball(
    corner: XYZ<f32>,
    first_direction: XYZ<f32>,
    second_direction: XYZ<f32>,
    angle: f32,
    radius: f32,
    segments: usize,
    output: &mut Vec<XYZ<f32>>,
) {
    let bisector = normalize(first_direction + second_direction);
    let center = corner + bisector * (radius / (angle * 0.5).sin());
    let axis = normalize(cross(first_direction, second_direction));
    for index in 0..=segments {
        let parameter = index as f32 / segments as f32;
        let direction = rotate_around_axis(bisector, axis, angle * parameter - angle * 0.5);
        output.push(center - direction * radius);
    }
}

pub(super) fn append_continuous_blend(
    boundary: ContinuousBlendBoundary,
    segments: usize,
    output: &mut Vec<XYZ<f32>>,
) {
    let start_tangent = normalize(boundary.corner - boundary.start);
    let end_tangent = normalize(boundary.end - boundary.corner);
    for index in 0..=segments {
        let parameter = index as f32 / segments as f32;
        let point = match boundary.continuity {
            0 => boundary.start + (boundary.end - boundary.start) * parameter,
            1 => hermite(
                boundary.start,
                boundary.end,
                start_tangent,
                end_tangent,
                parameter,
            ),
            _ => quintic_hermite(
                boundary.start,
                boundary.end,
                start_tangent,
                end_tangent,
                boundary.first_direction,
                boundary.second_direction,
                parameter,
            ),
        };
        output.push(point);
    }
}

pub(super) fn hermite(
    start: XYZ<f32>,
    end: XYZ<f32>,
    start_tangent: XYZ<f32>,
    end_tangent: XYZ<f32>,
    parameter: f32,
) -> XYZ<f32> {
    let t2 = parameter * parameter;
    let t3 = t2 * parameter;
    start * (2.0 * t3 - 3.0 * t2 + 1.0)
        + start_tangent * (t3 - 2.0 * t2 + parameter)
        + end * (-2.0 * t3 + 3.0 * t2)
        + end_tangent * (t3 - t2)
}

pub(super) fn quintic_hermite(
    start: XYZ<f32>,
    end: XYZ<f32>,
    start_tangent: XYZ<f32>,
    end_tangent: XYZ<f32>,
    start_second: XYZ<f32>,
    end_second: XYZ<f32>,
    parameter: f32,
) -> XYZ<f32> {
    let t2 = parameter * parameter;
    let t3 = t2 * parameter;
    let t4 = t3 * parameter;
    let t5 = t4 * parameter;
    start * (1.0 - 10.0 * t3 + 15.0 * t4 - 6.0 * t5)
        + start_tangent * (parameter - 6.0 * t3 + 8.0 * t4 - 3.0 * t5)
        + start_second * (0.5 * t2 - 1.5 * t3 + 1.5 * t4 - 0.5 * t5)
        + end * (10.0 * t3 - 15.0 * t4 + 6.0 * t5)
        + end_tangent * (-4.0 * t3 + 7.0 * t4 - 3.0 * t5)
        + end_second * (0.5 * t3 - t4 + 0.5 * t5)
}
