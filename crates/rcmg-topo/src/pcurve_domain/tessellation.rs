//! 参数环细分与浮点分辨率预算，独立于面域分类和拓扑装配。

use super::{
    ExactParameterLoop, OrientedPCurveSegment, PCurveDomainError, PCurveDomainOptions,
    ParametricCurve2D, distance, point_segment_distance,
};
use alloc::vec::Vec;

pub(super) fn resolved_options(
    loop_item: &ExactParameterLoop,
    mut options: PCurveDomainOptions,
) -> PCurveDomainOptions {
    let mut scale = 0.0_f32;
    for segment in &loop_item.segments {
        match &segment.curve {
            ParametricCurve2D::CircularArc { center, radius } => {
                scale = scale
                    .max(center[0].abs() + radius)
                    .max(center[1].abs() + radius);
            }
            ParametricCurve2D::EllipseArc {
                center,
                axis_u,
                axis_v,
            } => {
                for index in 0..2 {
                    scale =
                        scale.max(center[index].abs() + axis_u[index].abs() + axis_v[index].abs());
                }
            }
            ParametricCurve2D::Nurbs { control_points, .. } => {
                for point in control_points {
                    scale = scale.max(point[0].abs()).max(point[1].abs());
                }
            }
            ParametricCurve2D::AdaptivePolyline { points, .. } => {
                for point in points {
                    scale = scale.max(point[0].abs()).max(point[1].abs());
                }
            }
            ParametricCurve2D::Line { .. } => {
                for parameter in [segment.parameter_range.0, segment.parameter_range.1] {
                    if let Ok(point) = segment.curve.evaluate(parameter) {
                        scale = scale.max(point[0].abs()).max(point[1].abs());
                    }
                }
            }
        }
    }
    // 求值、差分及弦投影各有舍入；不能要求低于坐标表示能力的误差预算。
    options.tolerance = options.tolerance.max(scale * f32::EPSILON * 4.0);
    options
}

pub(super) fn tessellate_loop(
    loop_item: &ExactParameterLoop,
    options: PCurveDomainOptions,
    u_period: f32,
) -> Result<Vec<[f32; 2]>, PCurveDomainError> {
    tessellate_loop_with_continuity(loop_item, options, u_period, None)
}

pub(super) fn tessellate_loop_with_continuity(
    loop_item: &ExactParameterLoop,
    options: PCurveDomainOptions,
    u_period: f32,
    continuity: Option<super::PCurveContinuityBudget>,
) -> Result<Vec<[f32; 2]>, PCurveDomainError> {
    let options = resolved_options(loop_item, options);
    let mut points = Vec::<[f32; 2]>::new();
    let first_segment = loop_item
        .segments
        .first()
        .ok_or_else(|| open_loop(0, None, None, f32::INFINITY, options.tolerance))?;
    let first_endpoint_error = endpoint_error(first_segment);
    let mut previous_endpoint_error = first_endpoint_error;
    for (segment_index, segment) in loop_item.segments.iter().enumerate() {
        let current_endpoint_error = endpoint_error(segment);
        let (start, end) = if segment.reversed {
            (segment.parameter_range.1, segment.parameter_range.0)
        } else {
            segment.parameter_range
        };
        let mut start_point = segment
            .curve
            .evaluate(start)
            .map_err(|error| curve_error(segment, start, error))?;
        let u_shift = points.last().map_or(0.0, |previous| {
            periodic_shift(start_point[0], previous[0], u_period)
        });
        start_point[0] += u_shift;
        if let Some(previous) = points.last() {
            let gap = distance(*previous, start_point);
            let tolerance = continuity_tolerance(
                options.tolerance,
                previous_endpoint_error,
                current_endpoint_error,
            );
            if gap > tolerance
                && !continuity.is_some_and(|budget| budget.certifies_gap(*previous, start_point))
            {
                return Err(open_loop(
                    segment_index - 1,
                    Some(*previous),
                    Some(start_point),
                    gap,
                    tolerance,
                ));
            }
        }
        if points.is_empty() {
            points.push(start_point);
        }
        // 一条闭曲线或两条曲线可以形成合法面域；即使弦偏差已低于容差，仍需
        // 至少三个不重复采样点才能执行面积与奇偶分类。
        let minimum_parts = match loop_item.segments.len() {
            1 => 4,
            2 => 2,
            _ => 1,
        };
        let mut part_start = start;
        let mut part_start_point = start_point;
        for part in 1..=minimum_parts {
            let part_end = start + (end - start) * (part as f32 / minimum_parts as f32);
            let mut part_end_point = segment
                .curve
                .evaluate(part_end)
                .map_err(|error| curve_error(segment, part_end, error))?;
            part_end_point[0] += u_shift;
            subdivide(
                segment,
                part_start,
                part_end,
                part_start_point,
                part_end_point,
                0,
                options,
                u_shift,
                &mut points,
            )?;
            part_start = part_end;
            part_start_point = part_end_point;
        }
        previous_endpoint_error = current_endpoint_error;
    }
    if points.len() < 4 {
        return Err(open_loop(
            loop_item.segments.len(),
            None,
            None,
            f32::INFINITY,
            options.tolerance,
        ));
    }
    let closure_gap = distance(points[0], points[points.len() - 1]);
    let closure_tolerance = continuity_tolerance(
        options.tolerance,
        previous_endpoint_error,
        first_endpoint_error,
    );
    if closure_gap > closure_tolerance
        && !continuity
            .is_some_and(|budget| budget.certifies_gap(points[0], points[points.len() - 1]))
    {
        return Err(open_loop(
            loop_item.segments.len() - 1,
            Some(points[points.len() - 1]),
            Some(points[0]),
            closure_gap,
            closure_tolerance,
        ));
    }
    points.pop();
    Ok(points)
}

fn endpoint_error(segment: &OrientedPCurveSegment) -> f32 {
    match &segment.curve {
        ParametricCurve2D::AdaptivePolyline { max_deviation, .. } => *max_deviation,
        _ => 0.0,
    }
}

pub(super) fn curve_error(
    segment: &OrientedPCurveSegment,
    parameter: f32,
    error: crate::PCurveError,
) -> PCurveDomainError {
    PCurveDomainError::Curve {
        parameter_bits: parameter.to_bits(),
        native_range_bits: segment
            .curve
            .native_parameter_range()
            .map(|range| [range.0.to_bits(), range.1.to_bits()]),
        error,
    }
}

fn continuity_tolerance(base: f32, previous_error: f32, current_error: f32) -> f32 {
    base + previous_error + current_error
}

fn periodic_shift(value: f32, reference: f32, period: f32) -> f32 {
    if period.is_finite() && period > 0.0 {
        ((reference - value) / period).round() * period
    } else {
        0.0
    }
}

fn open_loop(
    junction: usize,
    previous_end: Option<[f32; 2]>,
    next_start: Option<[f32; 2]>,
    gap: f32,
    tolerance: f32,
) -> PCurveDomainError {
    PCurveDomainError::OpenLoop {
        junction,
        previous_end_bits: previous_end.map(|value| value.map(f32::to_bits)),
        next_start_bits: next_start.map(|value| value.map(f32::to_bits)),
        gap_bits: gap.to_bits(),
        tolerance_bits: tolerance.to_bits(),
    }
}

#[allow(clippy::too_many_arguments)]
fn subdivide(
    segment: &OrientedPCurveSegment,
    start: f32,
    end: f32,
    start_point: [f32; 2],
    end_point: [f32; 2],
    depth: u8,
    options: PCurveDomainOptions,
    u_shift: f32,
    points: &mut Vec<[f32; 2]>,
) -> Result<(), PCurveDomainError> {
    let middle = (start + end) * 0.5;
    let quarter_parameter = start + (end - start) * 0.25;
    let mut quarter = segment
        .curve
        .evaluate(quarter_parameter)
        .map_err(|error| curve_error(segment, quarter_parameter, error))?;
    quarter[0] += u_shift;
    let mut midpoint = segment
        .curve
        .evaluate(middle)
        .map_err(|error| curve_error(segment, middle, error))?;
    midpoint[0] += u_shift;
    let third_parameter = start + (end - start) * 0.75;
    let mut third = segment
        .curve
        .evaluate(third_parameter)
        .map_err(|error| curve_error(segment, third_parameter, error))?;
    third[0] += u_shift;
    let deviation = [quarter, midpoint, third]
        .into_iter()
        .map(|point| point_segment_distance(point, start_point, end_point))
        .fold(0.0_f32, f32::max);
    let excess = distance(start_point, quarter)
        + distance(quarter, midpoint)
        + distance(midpoint, third)
        + distance(third, end_point)
        - distance(start_point, end_point);
    if deviation <= options.tolerance && excess <= options.tolerance {
        points.push(end_point);
        return Ok(());
    }
    if depth >= options.max_depth || middle == start || middle == end {
        return Err(PCurveDomainError::SubdivisionLimit);
    }
    subdivide(
        segment,
        start,
        middle,
        start_point,
        midpoint,
        depth + 1,
        options,
        u_shift,
        points,
    )?;
    subdivide(
        segment,
        middle,
        end,
        midpoint,
        end_point,
        depth + 1,
        options,
        u_shift,
        points,
    )
}
