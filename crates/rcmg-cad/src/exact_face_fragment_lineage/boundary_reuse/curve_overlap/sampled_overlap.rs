//! 任意参数曲线的固定预算公共区间发现与仿射参数对应认证。

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use rcmg_topo::ParametricCurve2D;

use super::super::super::{BoundaryIntersectionCurveSide, BoundaryIntersectionStage};
use super::{BoundaryCurveEvaluationFailure, ParameterCurveOverlap};

const SEARCH_INTERVALS: usize = 64;
const SEARCH_ITERATIONS: usize = 24;
const CERTIFICATE_FRACTIONS: [f32; 9] = [0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0];

#[derive(Debug, Clone, Copy)]
struct EndpointMatch {
    first: f32,
    second: f32,
}

pub(super) fn certify_sampled_overlap(
    first: &ParametricCurve2D,
    first_range: (f32, f32),
    second: &ParametricCurve2D,
    second_range: (f32, f32),
    period: f32,
    tolerance: f32,
) -> Result<Option<ParameterCurveOverlap>, BoundaryCurveEvaluationFailure> {
    let mut matches = Vec::with_capacity(4);
    for parameter in [first_range.0, first_range.1] {
        let point = evaluate(first, parameter, BoundaryIntersectionCurveSide::Source)?;
        if let Some(second_parameter) = nearest_parameter(
            second,
            second_range,
            point,
            period,
            BoundaryIntersectionCurveSide::Boundary,
        )? && aligned_distance(
            point,
            evaluate(
                second,
                second_parameter,
                BoundaryIntersectionCurveSide::Boundary,
            )?,
            period,
        ) <= tolerance
        {
            push_unique(
                &mut matches,
                EndpointMatch {
                    first: parameter,
                    second: second_parameter,
                },
            );
        }
    }
    for parameter in [second_range.0, second_range.1] {
        let point = evaluate(second, parameter, BoundaryIntersectionCurveSide::Boundary)?;
        if let Some(first_parameter) = nearest_parameter(
            first,
            first_range,
            point,
            period,
            BoundaryIntersectionCurveSide::Source,
        )? && aligned_distance(
            evaluate(
                first,
                first_parameter,
                BoundaryIntersectionCurveSide::Source,
            )?,
            point,
            period,
        ) <= tolerance
        {
            push_unique(
                &mut matches,
                EndpointMatch {
                    first: first_parameter,
                    second: parameter,
                },
            );
        }
    }
    let overlap = widest_certified_pair(
        first,
        first_range,
        second,
        second_range,
        &matches,
        period,
        tolerance,
    )?;
    let Some(mut overlap) = overlap else {
        return Ok(None);
    };
    if (first_range.1 - first_range.0).signum() != (overlap.first.1 - overlap.first.0).signum() {
        overlap.first = (overlap.first.1, overlap.first.0);
        overlap.second = (overlap.second.1, overlap.second.0);
    }
    overlap.reversed = (overlap.first.1 - overlap.first.0).signum()
        != (overlap.second.1 - overlap.second.0).signum();
    Ok(Some(overlap))
}

#[allow(clippy::too_many_arguments)]
fn widest_certified_pair(
    first: &ParametricCurve2D,
    first_range: (f32, f32),
    second: &ParametricCurve2D,
    second_range: (f32, f32),
    matches: &[EndpointMatch],
    period: f32,
    tolerance: f32,
) -> Result<Option<ParameterCurveOverlap>, BoundaryCurveEvaluationFailure> {
    let first_span = (first_range.1 - first_range.0).abs();
    let second_span = (second_range.1 - second_range.0).abs();
    let mut best = None::<(f32, ParameterCurveOverlap)>;
    for (index, start) in matches.iter().enumerate() {
        for end in &matches[index + 1..] {
            let first_fraction = (end.first - start.first).abs() / first_span;
            let second_fraction = (end.second - start.second).abs() / second_span;
            if first_fraction <= f32::EPSILON || second_fraction <= f32::EPSILON {
                continue;
            }
            let candidate = ParameterCurveOverlap {
                first: (start.first, end.first),
                second: (start.second, end.second),
                reversed: false,
            };
            if aligned_distance(
                evaluate(
                    first,
                    candidate.first.0,
                    BoundaryIntersectionCurveSide::Source,
                )?,
                evaluate(
                    first,
                    candidate.first.1,
                    BoundaryIntersectionCurveSide::Source,
                )?,
                period,
            ) <= tolerance
            {
                continue;
            }
            if !certify_affine_correspondence(first, second, candidate, period, tolerance)? {
                continue;
            }
            let score = first_fraction + second_fraction;
            if best.is_none_or(|current| score > current.0) {
                best = Some((score, candidate));
            }
        }
    }
    Ok(best.map(|item| item.1))
}

fn certify_affine_correspondence(
    first: &ParametricCurve2D,
    second: &ParametricCurve2D,
    overlap: ParameterCurveOverlap,
    period: f32,
    tolerance: f32,
) -> Result<bool, BoundaryCurveEvaluationFailure> {
    for fraction in CERTIFICATE_FRACTIONS {
        let first_point = evaluate(
            first,
            lerp(overlap.first, fraction),
            BoundaryIntersectionCurveSide::Source,
        )?;
        let second_point = evaluate(
            second,
            lerp(overlap.second, fraction),
            BoundaryIntersectionCurveSide::Boundary,
        )?;
        if aligned_distance(first_point, second_point, period) > tolerance {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(in crate::exact_face_fragment_lineage::boundary_reuse) fn nearest_parameter(
    curve: &ParametricCurve2D,
    range: (f32, f32),
    point: [f32; 2],
    period: f32,
    side: BoundaryIntersectionCurveSide,
) -> Result<Option<f32>, BoundaryCurveEvaluationFailure> {
    if range.0 == range.1 {
        return Ok(None);
    }
    match curve {
        ParametricCurve2D::Line { .. } => {
            let start = evaluate(curve, range.0, side)?;
            let end = evaluate(curve, range.1, side)?;
            let fraction = closest_segment_fraction(point, start, end, period).0;
            return Ok(Some(lerp(range, fraction)));
        }
        ParametricCurve2D::AdaptivePolyline { parameters, .. } => {
            return nearest_polyline_parameter(curve, parameters, range, point, period, side);
        }
        _ => {}
    }
    nearest_sampled_parameter(curve, range, point, period, side)
}

fn nearest_polyline_parameter(
    curve: &ParametricCurve2D,
    parameters: &[f32],
    range: (f32, f32),
    point: [f32; 2],
    period: f32,
    side: BoundaryIntersectionCurveSide,
) -> Result<Option<f32>, BoundaryCurveEvaluationFailure> {
    let requested_low = range.0.min(range.1);
    let requested_high = range.0.max(range.1);
    let mut best = None::<(f32, f32)>;
    for pair in parameters.windows(2) {
        let low = pair[0].min(pair[1]).max(requested_low);
        let high = pair[0].max(pair[1]).min(requested_high);
        if high <= low {
            continue;
        }
        let segment_range = if pair[1] > pair[0] {
            (low, high)
        } else {
            (high, low)
        };
        let start = evaluate(curve, segment_range.0, side)?;
        let end = evaluate(curve, segment_range.1, side)?;
        let (fraction, distance) = closest_segment_fraction(point, start, end, period);
        let parameter = lerp(segment_range, fraction);
        if best.is_none_or(|current| distance < current.1) {
            best = Some((parameter, distance));
        }
    }
    Ok(best.map(|candidate| candidate.0))
}

fn closest_segment_fraction(
    point: [f32; 2],
    start: [f32; 2],
    end: [f32; 2],
    period: f32,
) -> (f32, f32) {
    let direction = [end[0] - start[0], end[1] - start[1]];
    let denominator = direction[0] * direction[0] + direction[1] * direction[1];
    if denominator == 0.0 {
        return (0.0, aligned_distance(point, start, period));
    }
    let middle_u = (start[0] + end[0]) * 0.5;
    let base_shift = if period.is_finite() && period > 0.0 {
        ((middle_u - point[0]) / period).round()
    } else {
        0.0
    };
    let mut best = (0.0_f32, f32::INFINITY);
    for offset in [-1.0_f32, 0.0, 1.0] {
        let shifted = if period.is_finite() && period > 0.0 {
            [point[0] + (base_shift + offset) * period, point[1]]
        } else if offset == 0.0 {
            point
        } else {
            continue;
        };
        let fraction = (((shifted[0] - start[0]) * direction[0]
            + (shifted[1] - start[1]) * direction[1])
            / denominator)
            .clamp(0.0, 1.0);
        let candidate = [
            start[0] + direction[0] * fraction,
            start[1] + direction[1] * fraction,
        ];
        let distance = (candidate[0] - shifted[0]).hypot(candidate[1] - shifted[1]);
        if distance < best.1 {
            best = (fraction, distance);
        }
    }
    best
}

fn nearest_sampled_parameter(
    curve: &ParametricCurve2D,
    range: (f32, f32),
    point: [f32; 2],
    period: f32,
    side: BoundaryIntersectionCurveSide,
) -> Result<Option<f32>, BoundaryCurveEvaluationFailure> {
    let mut best_index = 0_usize;
    let mut best_parameter = range.0;
    let mut best_distance = f32::INFINITY;
    for index in 0..=SEARCH_INTERVALS {
        let parameter = lerp(range, index as f32 / SEARCH_INTERVALS as f32);
        let distance = aligned_distance(point, evaluate(curve, parameter, side)?, period);
        if distance < best_distance {
            best_index = index;
            best_parameter = parameter;
            best_distance = distance;
        }
    }
    let low_index = best_index.saturating_sub(1);
    let high_index = (best_index + 1).min(SEARCH_INTERVALS);
    let mut low = lerp(range, low_index as f32 / SEARCH_INTERVALS as f32);
    let mut high = lerp(range, high_index as f32 / SEARCH_INTERVALS as f32);
    for _ in 0..SEARCH_ITERATIONS {
        let first = low + (high - low) / 3.0;
        let second = high - (high - low) / 3.0;
        let first_distance = aligned_distance(point, evaluate(curve, first, side)?, period);
        let second_distance = aligned_distance(point, evaluate(curve, second, side)?, period);
        if first_distance < best_distance {
            best_parameter = first;
            best_distance = first_distance;
        }
        if second_distance < best_distance {
            best_parameter = second;
            best_distance = second_distance;
        }
        if first_distance <= second_distance {
            high = second;
        } else {
            low = first;
        }
    }
    let middle = (low + high) * 0.5;
    let middle_distance = aligned_distance(point, evaluate(curve, middle, side)?, period);
    if middle_distance < best_distance {
        best_parameter = middle;
    }
    Ok(Some(best_parameter))
}

fn push_unique(matches: &mut Vec<EndpointMatch>, value: EndpointMatch) {
    if matches.iter().all(|existing| {
        existing.first.to_bits() != value.first.to_bits()
            || existing.second.to_bits() != value.second.to_bits()
    }) {
        matches.push(value);
    }
}

fn evaluate(
    curve: &ParametricCurve2D,
    parameter: f32,
    side: BoundaryIntersectionCurveSide,
) -> Result<[f32; 2], BoundaryCurveEvaluationFailure> {
    curve
        .evaluate(parameter)
        .map_err(|error| BoundaryCurveEvaluationFailure {
            side,
            stage: BoundaryIntersectionStage::OverlapSearch,
            parameter_bits: parameter.to_bits(),
            seam_reference_bits: None,
            error,
        })
}

fn lerp(range: (f32, f32), fraction: f32) -> f32 {
    range.0 + (range.1 - range.0) * fraction
}

fn aligned_distance(first: [f32; 2], mut second: [f32; 2], period: f32) -> f32 {
    if period.is_finite() && period > 0.0 {
        second[0] += ((first[0] - second[0]) / period).round() * period;
    }
    (first[0] - second[0]).hypot(first[1] - second[1])
}
