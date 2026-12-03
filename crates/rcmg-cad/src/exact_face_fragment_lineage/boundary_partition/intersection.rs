//! 两条参数曲线的有界候选生成与直接二维牛顿残差认证。

extern crate alloc;

#[cfg(test)]
mod tests;
mod broadphase;

use alloc::vec::Vec;
use rcmg_topo::{PCurveError, ParametricCurve2D};

use super::super::{
    BoundaryCurveEvaluationFailure, BoundaryCurveIntersectionLimit,
    BoundaryIntersectionCurveSide, BoundaryIntersectionLimitKind, BoundaryIntersectionStage,
};

const INITIAL_INTERVALS: usize = 16;
const MAX_SAMPLES: usize = 4096;
const MAX_PAIR_TESTS: usize = 262_144;
const MAX_NEWTON_ITERATIONS: usize = 16;
const MAX_CANDIDATE_DEPTH: u8 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BoundaryCurveIntersectionError {
    Evaluation(BoundaryCurveEvaluationFailure),
    ComplexityLimit(BoundaryCurveIntersectionLimit),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ParameterCurveIntersection {
    pub first: f32,
    pub second: f32,
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    parameter: f32,
    point: [f32; 2],
}

pub(super) fn intersect_parameter_curves(
    first: &ParametricCurve2D,
    first_range: (f32, f32),
    second: &ParametricCurve2D,
    second_range: (f32, f32),
    u_period: f32,
    tolerance: f32,
    max_depth: u8,
) -> Result<Vec<ParameterCurveIntersection>, BoundaryCurveIntersectionError> {
    let first_samples = sample_curve(
        first,
        first_range,
        u_period,
        tolerance,
        max_depth,
        BoundaryIntersectionCurveSide::Source,
    )?;
    let second_samples = sample_curve(
        second,
        second_range,
        u_period,
        tolerance,
        max_depth,
        BoundaryIntersectionCurveSide::Boundary,
    )?;
    let mut result = Vec::<ParameterCurveIntersection>::new();
    let candidate_pairs = broadphase::candidate_pairs(
        &first_samples,
        &second_samples,
        u_period,
        tolerance,
        MAX_PAIR_TESTS,
    )
    .map_err(|candidate_pairs| {
        BoundaryCurveIntersectionError::ComplexityLimit(BoundaryCurveIntersectionLimit {
            first_samples: first_samples.len(),
            second_samples: second_samples.len(),
            candidate_pairs,
            budget: MAX_PAIR_TESTS,
            kind: BoundaryIntersectionLimitKind::CandidatePairs,
        })
    })?;
    for candidate in candidate_pairs {
        let first_segment = &first_samples[candidate.first..=candidate.first + 1];
        let second_segment = &second_samples[candidate.second..=candidate.second + 1];
            let second_points = align_segment(
                first_segment[0].point,
                first_segment[1].point,
                second_segment[0].point,
                second_segment[1].point,
                u_period,
            );
            let Some((first_fraction, second_fraction)) = segment_crossing(
                first_segment[0].point,
                first_segment[1].point,
                second_points.0,
                second_points.1,
                tolerance,
            ) else {
                continue;
            };
            let seed = ParameterCurveIntersection {
                first: lerp(
                    first_segment[0].parameter,
                    first_segment[1].parameter,
                    first_fraction,
                ),
                second: lerp(
                    second_segment[0].parameter,
                    second_segment[1].parameter,
                    second_fraction,
                ),
            };
            let Some(refined) = refine(
                first,
                first_range,
                second,
                second_range,
                seed,
                u_period,
                tolerance,
            )? else {
                continue;
            };
            let point = evaluate(
                first,
                refined.first,
                BoundaryIntersectionCurveSide::Source,
                BoundaryIntersectionStage::Deduplication,
                None,
            )?;
            let mut unique = true;
            for existing in &result {
                let existing_point = evaluate(
                    first,
                    existing.first,
                    BoundaryIntersectionCurveSide::Source,
                    BoundaryIntersectionStage::Deduplication,
                    None,
                )?;
                if distance(existing_point, point) <= tolerance {
                    unique = false;
                    break;
                }
            }
            if unique {
                result.push(refined);
            }
    }
    result.sort_by(|first, second| first.first.total_cmp(&second.first));
    Ok(result)
}

fn sample_curve(
    curve: &ParametricCurve2D,
    range: (f32, f32),
    period: f32,
    tolerance: f32,
    max_depth: u8,
    side: BoundaryIntersectionCurveSide,
) -> Result<Vec<Sample>, BoundaryCurveIntersectionError> {
    let first = Sample {
        parameter: range.0,
        point: evaluate(
            curve,
            range.0,
            side,
            BoundaryIntersectionStage::Sampling,
            None,
        )?,
    };
    let mut result = alloc::vec![first];
    let mut previous = first;
    for index in 1..=INITIAL_INTERVALS {
        let parameter = lerp(range.0, range.1, index as f32 / INITIAL_INTERVALS as f32);
        let mut point = evaluate(
            curve,
            parameter,
            side,
            BoundaryIntersectionStage::Sampling,
            Some(previous.point[0]),
        )?;
        point[0] = unwrap_near(point[0], previous.point[0], period);
        let current = Sample { parameter, point };
        subdivide(
            curve,
            previous,
            current,
            period,
            tolerance,
            max_depth.min(MAX_CANDIDATE_DEPTH),
            side,
            0,
            &mut result,
        )?;
        previous = current;
    }
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn subdivide(
    curve: &ParametricCurve2D,
    start: Sample,
    end: Sample,
    period: f32,
    tolerance: f32,
    max_depth: u8,
    side: BoundaryIntersectionCurveSide,
    depth: u8,
    result: &mut Vec<Sample>,
) -> Result<(), BoundaryCurveIntersectionError> {
    let middle_parameter = (start.parameter + end.parameter) * 0.5;
    let mut middle_point = evaluate(
        curve,
        middle_parameter,
        side,
        BoundaryIntersectionStage::Subdivision,
        Some((start.point[0] + end.point[0]) * 0.5),
    )?;
    middle_point[0] = unwrap_near(middle_point[0], (start.point[0] + end.point[0]) * 0.5, period);
    if point_segment_distance(middle_point, start.point, end.point) <= tolerance {
        if result.len() >= MAX_SAMPLES {
            return Err(BoundaryCurveIntersectionError::ComplexityLimit(
                sampling_limit(side, result.len()),
            ));
        }
        result.push(end);
        return Ok(());
    }
    if depth >= max_depth || middle_parameter == start.parameter || middle_parameter == end.parameter {
        // 折线只负责为直接曲线求解器提供确定候选，不能因候选未达到最终残差
        // 容差而拒绝有效解析曲线；最终交点仍由原始 p-curve 牛顿残差认证。
        if result.len() >= MAX_SAMPLES {
            return Err(BoundaryCurveIntersectionError::ComplexityLimit(
                sampling_limit(side, result.len()),
            ));
        }
        result.push(end);
        return Ok(());
    }
    let middle = Sample {
        parameter: middle_parameter,
        point: middle_point,
    };
    subdivide(
        curve,
        start,
        middle,
        period,
        tolerance,
        max_depth,
        side,
        depth + 1,
        result,
    )?;
    subdivide(
        curve,
        middle,
        end,
        period,
        tolerance,
        max_depth,
        side,
        depth + 1,
        result,
    )
}

fn sampling_limit(
    side: BoundaryIntersectionCurveSide,
    samples: usize,
) -> BoundaryCurveIntersectionLimit {
    BoundaryCurveIntersectionLimit {
        first_samples: if side == BoundaryIntersectionCurveSide::Source {
            samples
        } else {
            0
        },
        second_samples: if side == BoundaryIntersectionCurveSide::Boundary {
            samples
        } else {
            0
        },
        candidate_pairs: 0,
        budget: MAX_SAMPLES,
        kind: if side == BoundaryIntersectionCurveSide::Source {
            BoundaryIntersectionLimitKind::SourceSampling
        } else {
            BoundaryIntersectionLimitKind::BoundarySampling
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn refine(
    first: &ParametricCurve2D,
    first_range: (f32, f32),
    second: &ParametricCurve2D,
    second_range: (f32, f32),
    mut value: ParameterCurveIntersection,
    period: f32,
    tolerance: f32,
) -> Result<Option<ParameterCurveIntersection>, BoundaryCurveIntersectionError> {
    for _ in 0..MAX_NEWTON_ITERATIONS {
        let first_point = evaluate(
            first,
            value.first,
            BoundaryIntersectionCurveSide::Source,
            BoundaryIntersectionStage::Newton,
            None,
        )?;
        let mut second_point = evaluate(
            second,
            value.second,
            BoundaryIntersectionCurveSide::Boundary,
            BoundaryIntersectionStage::Newton,
            Some(first_point[0]),
        )?;
        second_point[0] = unwrap_near(second_point[0], first_point[0], period);
        let residual = [first_point[0] - second_point[0], first_point[1] - second_point[1]];
        if length(residual) <= tolerance {
            return Ok(Some(value));
        }
        let first_derivative = derivative(
            first,
            value.first,
            first_range,
            period,
            BoundaryIntersectionCurveSide::Source,
        )?;
        let second_derivative = derivative(
            second,
            value.second,
            second_range,
            period,
            BoundaryIntersectionCurveSide::Boundary,
        )?;
        let determinant = cross(first_derivative, second_derivative);
        if directions_are_parallel(first_derivative, second_derivative, determinant) {
            return Ok(None);
        }
        let first_step = -cross(residual, second_derivative) / determinant;
        let second_step = -cross(residual, first_derivative) / determinant;
        let next = ParameterCurveIntersection {
            first: clamp(value.first + first_step, first_range),
            second: clamp(value.second + second_step, second_range),
        };
        if next.first == value.first && next.second == value.second {
            return Ok(None);
        }
        value = next;
    }
    Ok(None)
}

fn derivative(
    curve: &ParametricCurve2D,
    parameter: f32,
    range: (f32, f32),
    period: f32,
    side: BoundaryIntersectionCurveSide,
) -> Result<[f32; 2], BoundaryCurveIntersectionError> {
    let span = (range.1 - range.0).abs();
    let delta = (span * 1.0e-3)
        .max(parameter.abs().max(1.0) * f32::EPSILON.sqrt())
        .min(span * 0.25);
    let start = clamp(parameter - delta, range);
    let end = clamp(parameter + delta, range);
    if start == end {
        return Err(BoundaryCurveIntersectionError::Evaluation(
            BoundaryCurveEvaluationFailure {
                side,
                stage: BoundaryIntersectionStage::Derivative,
                parameter_bits: parameter.to_bits(),
                seam_reference_bits: None,
                error: PCurveError::ParameterOutOfDomain,
            },
        ));
    }
    let first = evaluate(
        curve,
        start,
        side,
        BoundaryIntersectionStage::Derivative,
        None,
    )?;
    let mut second = evaluate(
        curve,
        end,
        side,
        BoundaryIntersectionStage::Derivative,
        Some(first[0]),
    )?;
    second[0] = unwrap_near(second[0], first[0], period);
    Ok([
        (second[0] - first[0]) / (end - start),
        (second[1] - first[1]) / (end - start),
    ])
}

fn evaluate(
    curve: &ParametricCurve2D,
    parameter: f32,
    side: BoundaryIntersectionCurveSide,
    stage: BoundaryIntersectionStage,
    seam_reference: Option<f32>,
) -> Result<[f32; 2], BoundaryCurveIntersectionError> {
    curve.evaluate(parameter).map_err(|error| {
        BoundaryCurveIntersectionError::Evaluation(BoundaryCurveEvaluationFailure {
            side,
            stage,
            parameter_bits: parameter.to_bits(),
            seam_reference_bits: seam_reference.map(f32::to_bits),
            error,
        })
    })
}

fn align_segment(
    first_start: [f32; 2],
    first_end: [f32; 2],
    mut second_start: [f32; 2],
    mut second_end: [f32; 2],
    period: f32,
) -> ([f32; 2], [f32; 2]) {
    if period.is_finite() && period > 0.0 {
        let first_center = (first_start[0] + first_end[0]) * 0.5;
        let second_center = (second_start[0] + second_end[0]) * 0.5;
        let shift = ((first_center - second_center) / period).round() * period;
        second_start[0] += shift;
        second_end[0] += shift;
    }
    (second_start, second_end)
}

fn segment_crossing(
    first_start: [f32; 2],
    first_end: [f32; 2],
    second_start: [f32; 2],
    second_end: [f32; 2],
    tolerance: f32,
) -> Option<(f32, f32)> {
    let first = subtract(first_end, first_start);
    let second = subtract(second_end, second_start);
    let denominator = cross(first, second);
    if directions_are_parallel(first, second, denominator) {
        return None;
    }
    let offset = subtract(second_start, first_start);
    let first_parameter = cross(offset, second) / denominator;
    let second_parameter = cross(offset, first) / denominator;
    let parameter_slack = tolerance.max(f32::EPSILON * 16.0);
    (first_parameter >= -parameter_slack
        && first_parameter <= 1.0 + parameter_slack
        && second_parameter >= -parameter_slack
        && second_parameter <= 1.0 + parameter_slack)
        .then_some((
            first_parameter.clamp(0.0, 1.0),
            second_parameter.clamp(0.0, 1.0),
        ))
}

/// 叉积必须按两个方向的长度归一化判断；绝对 `EPSILON` 会把经过细分的短线段
/// 错判为平行，从而在候选阶段静默丢失真实交点。
fn directions_are_parallel(first: [f32; 2], second: [f32; 2], determinant: f32) -> bool {
    let scale = length(first) * length(second);
    scale <= f32::MIN_POSITIVE || determinant.abs() <= f32::EPSILON * scale
}

fn point_segment_distance(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let edge = subtract(end, start);
    let length_squared = edge[0] * edge[0] + edge[1] * edge[1];
    if length_squared <= 0.0 {
        return distance(point, start);
    }
    let offset = subtract(point, start);
    let parameter = ((offset[0] * edge[0] + offset[1] * edge[1]) / length_squared)
        .clamp(0.0, 1.0);
    distance(point, [start[0] + edge[0] * parameter, start[1] + edge[1] * parameter])
}

fn unwrap_near(value: f32, reference: f32, period: f32) -> f32 {
    if period.is_finite() && period > 0.0 {
        value + ((reference - value) / period).round() * period
    } else {
        value
    }
}

fn clamp(value: f32, range: (f32, f32)) -> f32 {
    value.clamp(range.0.min(range.1), range.0.max(range.1))
}

fn lerp(start: f32, end: f32, fraction: f32) -> f32 {
    start + (end - start) * fraction
}

fn subtract(first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
    [first[0] - second[0], first[1] - second[1]]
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
