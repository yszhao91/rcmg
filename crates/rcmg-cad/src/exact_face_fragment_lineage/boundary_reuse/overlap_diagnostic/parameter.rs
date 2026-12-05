//! 原参数域整段重合认证，保留全部离散点和偏差预算。
use super::*;

pub(super) struct ParameterOverlapAnalysis {
    pub(super) overlap: Option<ParameterCurveOverlap>,
    pub(super) seam_shift_bits: Option<u32>,
    pub(super) max_residual_bits: Option<u32>,
    pub(super) minimum_alignment_bits: Option<u32>,
    pub(super) source_deviation_bits: Option<u32>,
    pub(super) boundary_deviation_bits: Option<u32>,
    pub(super) failure_rule: WholeBoundaryOverlapFailureRule,
}

pub(super) fn analyze_parameter_overlap(
    source: &ParametricCurve2D,
    source_range: (f32, f32),
    boundary: &ParametricCurve2D,
    boundary_range: (f32, f32),
    period: f32,
    tolerance: f32,
) -> ParameterOverlapAnalysis {
    match certify_nurbs_ellipse_overlap(source, source_range, boundary, boundary_range, tolerance) {
        BoundedParameterOverlap::Certified(overlap) => {
            return ParameterOverlapAnalysis {
                overlap: Some(overlap),
                seam_shift_bits: None,
                max_residual_bits: None,
                minimum_alignment_bits: None,
                source_deviation_bits: None,
                boundary_deviation_bits: None,
                failure_rule: WholeBoundaryOverlapFailureRule::UnsupportedSpatialCurveCombination,
            };
        }
        BoundedParameterOverlap::Rejected => {
            return parameter_failure(
                source,
                boundary,
                WholeBoundaryOverlapFailureRule::ParameterOverlapNotCertified,
            );
        }
        BoundedParameterOverlap::Unsupported => {}
    }
    let (
        ParametricCurve2D::AdaptivePolyline {
            parameters,
            max_deviation,
            ..
        },
        ParametricCurve2D::Line { .. },
    ) = (source, boundary)
    else {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::UnsupportedParameterCurveCombination,
        );
    };
    if source.validate().is_err() || boundary.validate().is_err() {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::InvalidParameterCurve,
        );
    }
    let Some(source_parameters) = clipped_parameters(parameters, source_range) else {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::NonMonotonicParameterMapping,
        );
    };
    let Some(source_points) = source_parameters
        .iter()
        .map(|parameter| source.evaluate(*parameter).ok())
        .collect::<Option<Vec<_>>>()
    else {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::InvalidParameterCurve,
        );
    };
    let Ok(mut boundary_start) = boundary.evaluate(boundary_range.0) else {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::InvalidParameterCurve,
        );
    };
    let Ok(mut boundary_end) = boundary.evaluate(boundary_range.1) else {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::InvalidParameterCurve,
        );
    };
    let seam_shift = periodic_shift(
        (boundary_start[0] + boundary_end[0]) * 0.5,
        source_points[source_points.len() / 2][0],
        period,
    );
    boundary_start[0] += seam_shift;
    boundary_end[0] += seam_shift;
    let direction = [
        boundary_end[0] - boundary_start[0],
        boundary_end[1] - boundary_start[1],
    ];
    let denominator = dot(direction, direction);
    if denominator == 0.0 {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::InvalidParameterCurve,
        );
    }
    let mut fractions = Vec::with_capacity(source_points.len());
    let mut maximum_distance = 0.0_f32;
    let mut maximum_coverage_excess = 0.0_f32;
    for point in &source_points {
        let fraction = dot(subtract(*point, boundary_start), direction) / denominator;
        maximum_coverage_excess = maximum_coverage_excess
            .max((-fraction).max(0.0))
            .max((fraction - 1.0).max(0.0));
        let projection = add(boundary_start, scale(direction, fraction));
        maximum_distance = maximum_distance.max(distance(*point, projection));
        fractions.push(fraction);
    }
    if maximum_coverage_excess > 0.0 {
        return ParameterOverlapAnalysis {
            overlap: None,
            seam_shift_bits: Some(seam_shift.to_bits()),
            max_residual_bits: Some(maximum_coverage_excess.to_bits()),
            minimum_alignment_bits: None,
            source_deviation_bits: Some(max_deviation.to_bits()),
            boundary_deviation_bits: Some(0.0_f32.to_bits()),
            failure_rule: WholeBoundaryOverlapFailureRule::EndpointCoverage,
        };
    }
    let overall_direction = (fractions[fractions.len() - 1] - fractions[0]).signum();
    if overall_direction == 0.0
        || fractions
            .windows(2)
            .any(|pair| (pair[1] - pair[0]).signum() != overall_direction)
    {
        return parameter_failure(
            source,
            boundary,
            WholeBoundaryOverlapFailureRule::NonMonotonicParameterMapping,
        );
    }
    let mut minimum_alignment = 1.0_f32;
    for segment in source_points.windows(2) {
        let segment_direction = subtract(segment[1], segment[0]);
        let segment_length = length(segment_direction);
        if segment_length == 0.0 {
            return parameter_failure(
                source,
                boundary,
                WholeBoundaryOverlapFailureRule::NonMonotonicParameterMapping,
            );
        }
        minimum_alignment = minimum_alignment
            .min(dot(segment_direction, direction).abs() / (segment_length * denominator.sqrt()));
    }
    if maximum_distance + *max_deviation > tolerance {
        return ParameterOverlapAnalysis {
            overlap: None,
            seam_shift_bits: Some(seam_shift.to_bits()),
            max_residual_bits: Some(maximum_distance.to_bits()),
            minimum_alignment_bits: Some(minimum_alignment.to_bits()),
            source_deviation_bits: Some(max_deviation.to_bits()),
            boundary_deviation_bits: Some(0.0_f32.to_bits()),
            failure_rule: WholeBoundaryOverlapFailureRule::DeviationBudgetExceeded,
        };
    }
    let second = (
        lerp(boundary_range, fractions[0]),
        lerp(boundary_range, fractions[fractions.len() - 1]),
    );
    ParameterOverlapAnalysis {
        overlap: Some(ParameterCurveOverlap {
            first: source_range,
            second,
            reversed: (source_range.1 - source_range.0).signum() != (second.1 - second.0).signum(),
        }),
        seam_shift_bits: Some(seam_shift.to_bits()),
        max_residual_bits: Some(maximum_distance.to_bits()),
        minimum_alignment_bits: Some(minimum_alignment.to_bits()),
        source_deviation_bits: Some(max_deviation.to_bits()),
        boundary_deviation_bits: Some(0.0_f32.to_bits()),
        failure_rule: WholeBoundaryOverlapFailureRule::UnsupportedSpatialCurveCombination,
    }
}

fn clipped_parameters(parameters: &[f32], range: (f32, f32)) -> Option<Vec<f32>> {
    if range.0 == range.1 {
        return None;
    }
    let ascending = range.1 > range.0;
    let low = range.0.min(range.1);
    let high = range.0.max(range.1);
    let mut result = Vec::with_capacity(parameters.len() + 2);
    result.push(range.0);
    result.extend(
        parameters
            .iter()
            .copied()
            .filter(|parameter| *parameter > low && *parameter < high),
    );
    result.sort_by(|first, second| {
        if ascending {
            first.total_cmp(second)
        } else {
            second.total_cmp(first)
        }
    });
    result.push(range.1);
    result
        .windows(2)
        .all(|pair| {
            if ascending {
                pair[1] > pair[0]
            } else {
                pair[1] < pair[0]
            }
        })
        .then_some(result)
}
