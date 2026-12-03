//! 原始参数曲线共线/共圆支撑上的确定区间求交与残差认证。

mod circular_arc;
mod ellipse;
pub(super) mod sampled_overlap;

pub(crate) use circular_arc::{
    CircularArcCertificateFailureRule, certify_circular_arc_overlap, certify_native_gap_mapping,
};
use ellipse::certify_ellipse_overlap;

use rcmg_topo::ParametricCurve2D;

use super::super::{
    BoundaryCurveEvaluationFailure, BoundaryIntersectionCurveSide, BoundaryIntersectionStage,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ParameterCurveOverlap {
    pub first: (f32, f32),
    pub second: (f32, f32),
    pub reversed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct AffineLineSupport {
    origin: [f32; 2],
    direction: [f32; 2],
}

pub(super) fn certify_parameter_curve_overlap(
    first: &ParametricCurve2D,
    first_range: (f32, f32),
    second: &ParametricCurve2D,
    second_range: (f32, f32),
    u_period: f32,
    tolerance: f32,
) -> Result<Option<ParameterCurveOverlap>, BoundaryCurveEvaluationFailure> {
    match super::parameter_overlap_certificate::certify_nurbs_ellipse_overlap(
        first,
        first_range,
        second,
        second_range,
        tolerance,
    ) {
        super::parameter_overlap_certificate::BoundedParameterOverlap::Certified(overlap) => {
            return Ok(Some(overlap));
        }
        super::parameter_overlap_certificate::BoundedParameterOverlap::Rejected => return Ok(None),
        super::parameter_overlap_certificate::BoundedParameterOverlap::Unsupported => {}
    }
    let first_line = affine_line(
        first,
        first_range,
        tolerance,
        BoundaryIntersectionCurveSide::Source,
    )?;
    let second_line = affine_line(
        second,
        second_range,
        tolerance,
        BoundaryIntersectionCurveSide::Boundary,
    )?;
    let result = if let (Some(first_line), Some(second_line)) = (first_line, second_line) {
        line_overlap(
            first_line.origin,
            first_line.direction,
            first_range,
            second_line.origin,
            second_line.direction,
            second_range,
            u_period,
            tolerance,
        )
    } else {
        match (first, second) {
            (
                ParametricCurve2D::CircularArc {
                    center: first_center,
                    radius: first_radius,
                },
                ParametricCurve2D::CircularArc {
                    center: second_center,
                    radius: second_radius,
                },
            ) if aligned_distance(*first_center, *second_center, u_period) <= tolerance
                && (*first_radius - *second_radius).abs() <= tolerance =>
            {
                angular_overlap(first_range, second_range)
            }
            (
                ParametricCurve2D::EllipseArc {
                    center: first_center,
                    axis_u: first_u,
                    axis_v: first_v,
                },
                ParametricCurve2D::EllipseArc {
                    center: second_center,
                    axis_u: second_u,
                    axis_v: second_v,
                },
            ) => certify_ellipse_overlap(
                *first_center,
                *first_u,
                *first_v,
                first_range,
                *second_center,
                *second_u,
                *second_v,
                second_range,
                u_period,
                tolerance,
            ),
            _ => None,
        }
    };
    let result = match result {
        Some(overlap) => Some(overlap),
        None => sampled_overlap::certify_sampled_overlap(
            first,
            first_range,
            second,
            second_range,
            u_period,
            tolerance,
        )?,
    };
    let Some(overlap) = result else {
        return Ok(None);
    };
    for fraction in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        let first_point = evaluate(
            first,
            lerp(overlap.first.0, overlap.first.1, fraction),
            BoundaryIntersectionCurveSide::Source,
            BoundaryIntersectionStage::OverlapCertificate,
        )?;
        let mut second_point = evaluate(
            second,
            lerp(overlap.second.0, overlap.second.1, fraction),
            BoundaryIntersectionCurveSide::Boundary,
            BoundaryIntersectionStage::OverlapCertificate,
        )?;
        second_point[0] = unwrap_near(second_point[0], first_point[0], u_period);
        if distance(first_point, second_point) > tolerance {
            return Ok(None);
        }
    }
    Ok(Some(overlap))
}

fn affine_line(
    curve: &ParametricCurve2D,
    range: (f32, f32),
    tolerance: f32,
    side: BoundaryIntersectionCurveSide,
) -> Result<Option<AffineLineSupport>, BoundaryCurveEvaluationFailure> {
    let span = range.1 - range.0;
    if !span.is_finite() || span.abs() <= f32::EPSILON {
        return Ok(None);
    }
    let start = evaluate(
        curve,
        range.0,
        side,
        BoundaryIntersectionStage::OverlapSupport,
    )?;
    let end = evaluate(
        curve,
        range.1,
        side,
        BoundaryIntersectionStage::OverlapSupport,
    )?;
    let direction = [(end[0] - start[0]) / span, (end[1] - start[1]) / span];
    if length(direction) <= f32::EPSILON {
        return Ok(None);
    }
    let origin = [
        start[0] - direction[0] * range.0,
        start[1] - direction[1] * range.0,
    ];
    for fraction in [0.25_f32, 0.5, 0.75] {
        let parameter = lerp(range.0, range.1, fraction);
        let actual = evaluate(
            curve,
            parameter,
            side,
            BoundaryIntersectionStage::OverlapSupport,
        )?;
        if distance(actual, point(origin, direction, parameter)) > tolerance {
            return Ok(None);
        }
    }
    Ok(Some(AffineLineSupport { origin, direction }))
}

#[allow(clippy::too_many_arguments)]
fn line_overlap(
    first_origin: [f32; 2],
    first_direction: [f32; 2],
    first_range: (f32, f32),
    mut second_origin: [f32; 2],
    second_direction: [f32; 2],
    second_range: (f32, f32),
    period: f32,
    tolerance: f32,
) -> Option<ParameterCurveOverlap> {
    let first_middle = point(first_origin, first_direction, midpoint(first_range));
    let second_middle = point(second_origin, second_direction, midpoint(second_range));
    second_origin[0] = unwrap_near(
        second_origin[0],
        first_middle[0] - second_middle[0] + second_origin[0],
        period,
    );
    let first_length = length(first_direction);
    let second_length = length(second_direction);
    if first_length <= f32::EPSILON
        || second_length <= f32::EPSILON
        || cross(first_direction, second_direction).abs() > tolerance * first_length * second_length
        || point_line_distance(first_origin, second_origin, second_direction) > tolerance
    {
        return None;
    }
    let second_start_on_first = project_parameter(
        point(second_origin, second_direction, second_range.0),
        first_origin,
        first_direction,
    );
    let second_end_on_first = project_parameter(
        point(second_origin, second_direction, second_range.1),
        first_origin,
        first_direction,
    );
    let low = first_range
        .0
        .min(first_range.1)
        .max(second_start_on_first.min(second_end_on_first));
    let high = first_range
        .0
        .max(first_range.1)
        .min(second_start_on_first.max(second_end_on_first));
    if !low.is_finite() || !high.is_finite() || high <= low {
        return None;
    }
    if distance(
        point(first_origin, first_direction, high),
        point(first_origin, first_direction, low),
    ) <= tolerance
    {
        return None;
    }
    let first = oriented_range(low, high, first_range);
    let second = (
        project_parameter(
            point(first_origin, first_direction, first.0),
            second_origin,
            second_direction,
        ),
        project_parameter(
            point(first_origin, first_direction, first.1),
            second_origin,
            second_direction,
        ),
    );
    Some(ParameterCurveOverlap {
        first,
        second,
        reversed: (first.1 - first.0).signum() != (second.1 - second.0).signum(),
    })
}

pub(crate) fn angular_overlap(
    first_range: (f32, f32),
    second_range: (f32, f32),
) -> Option<ParameterCurveOverlap> {
    let first_low = first_range.0.min(first_range.1);
    let first_high = first_range.0.max(first_range.1);
    let mut best = None::<(f32, f32, f32)>;
    for shift_index in -2_i32..=2 {
        let shift = shift_index as f32 * core::f32::consts::TAU;
        let second_low = second_range.0.min(second_range.1) + shift;
        let second_high = second_range.0.max(second_range.1) + shift;
        let low = first_low.max(second_low);
        let high = first_high.min(second_high);
        if high > low && best.is_none_or(|current| high - low > current.1 - current.0) {
            best = Some((low, high, shift));
        }
    }
    let (low, high, shift) = best?;
    let first = oriented_range(low, high, first_range);
    let second_values = (first.0 - shift, first.1 - shift);
    let second = if second_range.1 >= second_range.0 {
        second_values
    } else {
        (second_values.1, second_values.0)
    };
    Some(ParameterCurveOverlap {
        first,
        second,
        reversed: (first.1 - first.0).signum() != (second.1 - second.0).signum(),
    })
}

fn project_parameter(point: [f32; 2], origin: [f32; 2], direction: [f32; 2]) -> f32 {
    dot(subtract(point, origin), direction) / dot(direction, direction)
}

fn point_line_distance(point: [f32; 2], origin: [f32; 2], direction: [f32; 2]) -> f32 {
    cross(subtract(point, origin), direction).abs() / length(direction)
}

fn aligned_distance(first: [f32; 2], mut second: [f32; 2], period: f32) -> f32 {
    second[0] = unwrap_near(second[0], first[0], period);
    distance(first, second)
}

fn oriented_range(low: f32, high: f32, source: (f32, f32)) -> (f32, f32) {
    if source.1 >= source.0 {
        (low, high)
    } else {
        (high, low)
    }
}

fn midpoint(range: (f32, f32)) -> f32 {
    (range.0 + range.1) * 0.5
}
fn point(origin: [f32; 2], direction: [f32; 2], parameter: f32) -> [f32; 2] {
    [
        origin[0] + direction[0] * parameter,
        origin[1] + direction[1] * parameter,
    ]
}
fn lerp(start: f32, end: f32, fraction: f32) -> f32 {
    start + (end - start) * fraction
}
fn unwrap_near(value: f32, reference: f32, period: f32) -> f32 {
    if period.is_finite() && period > 0.0 {
        value + ((reference - value) / period).round() * period
    } else {
        value
    }
}
fn subtract(first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
    [first[0] - second[0], first[1] - second[1]]
}
fn dot(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[0] + first[1] * second[1]
}
fn cross(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[1] - first[1] * second[0]
}
fn length(value: [f32; 2]) -> f32 {
    value[0].hypot(value[1])
}
fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    length(subtract(first, second))
}

fn evaluate(
    curve: &ParametricCurve2D,
    parameter: f32,
    side: BoundaryIntersectionCurveSide,
    stage: BoundaryIntersectionStage,
) -> Result<[f32; 2], BoundaryCurveEvaluationFailure> {
    curve
        .evaluate(parameter)
        .map_err(|error| BoundaryCurveEvaluationFailure {
            side,
            stage,
            parameter_bits: parameter.to_bits(),
            seam_reference_bits: None,
            error,
        })
}
