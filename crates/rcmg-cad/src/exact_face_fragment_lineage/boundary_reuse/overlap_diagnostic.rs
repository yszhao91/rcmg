//! 按曲线类型生成可证明的整段边界重合证书与失败诊断。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};

use super::{
    BoundaryOccurrence,
    curve_overlap::{
        CircularArcCertificateFailureRule, ParameterCurveOverlap, certify_circular_arc_overlap,
    },
    parameter_overlap_certificate::{
        BoundedParameterOverlap, certify_nurbs_ellipse_overlap,
    },
    spatial_overlap_certificate::{BoundedSpatialCertificate, certify_nurbs_circular_arc},
};
use crate::exact_face_fragment_lineage::{
    ParametricCurve2DKind, WholeBoundaryOverlapCandidateDiagnostics,
    WholeBoundaryOverlapFailureRule,
};
use crate::exact_brep_diagnostics::curve_kind;
use crate::{ExactIntersectionEdge, IntersectionMaterializeOptions};

pub(super) struct WholeBoundaryOverlapProbe {
    pub diagnostic: WholeBoundaryOverlapCandidateDiagnostics,
    pub certified_overlap: Option<ParameterCurveOverlap>,
}

pub(super) struct WholeBoundaryOverlapContext<'a> {
    pub topology: &'a rcmg_topo::BRepTopology,
    pub edge: &'a ExactIntersectionEdge,
    pub source_curve: &'a CurveGeometry,
    pub source_pcurve: &'a ParametricCurve2D,
    pub source_range: (f32, f32),
    pub boundary: &'a BoundaryOccurrence,
    pub period: f32,
    pub options: IntersectionMaterializeOptions,
}

/// 空间解析曲线最大公共区间的判定结果。
pub(super) enum AnalyticSpatialOverlap {
    /// 两区间共用同一解析支撑，返回其最大公共区间。
    Certified(ParameterCurveOverlap),
    /// 曲线类型受支持，但解析支撑或有界区间不重合。
    Rejected,
    /// 当前曲线组合没有解析区间求交器，允许回退到参数域认证。
    Unsupported,
}

/// 直接在三维解析曲线上求最大公共区间，避免参数面表达引入渐近切分。
pub(super) fn analytic_spatial_overlap(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    tolerance: f32,
) -> AnalyticSpatialOverlap {
    let line_family = |curve: &CurveGeometry| {
        matches!(curve, CurveGeometry::Line { .. } | CurveGeometry::Nurbs(_))
    };
    let Some((source_start, source_end)) = affine_spatial_line(source) else {
        return if line_family(source) && line_family(boundary) {
            AnalyticSpatialOverlap::Rejected
        } else {
            AnalyticSpatialOverlap::Unsupported
        };
    };
    let Some((boundary_start, boundary_end)) = affine_spatial_line(boundary) else {
        return if line_family(source) && line_family(boundary) {
            AnalyticSpatialOverlap::Rejected
        } else {
            AnalyticSpatialOverlap::Unsupported
        };
    };
    let source_direction = source_end - source_start;
    let boundary_direction = boundary_end - boundary_start;
    let source_length = source_direction.length();
    let boundary_length = boundary_direction.length();
    if !tolerance.is_finite()
        || tolerance < 0.0
        || source_length <= f32::EPSILON
        || boundary_length <= f32::EPSILON
        || source_direction.cross(boundary_direction).length()
            > tolerance * source_length * boundary_length
        || (boundary_start - source_start)
            .cross(source_direction)
            .length()
            / source_length
            > tolerance
    {
        return AnalyticSpatialOverlap::Rejected;
    }
    let boundary_points = [
        rcmg_topo::evaluate_curve(boundary, boundary_range.0),
        rcmg_topo::evaluate_curve(boundary, boundary_range.1),
    ];
    let source_denominator = source_direction.dot(source_direction);
    let boundary_on_source = boundary_points
        .map(|point| (point - source_start).dot(source_direction) / source_denominator);
    let low = source_range
        .0
        .min(source_range.1)
        .max(boundary_on_source[0].min(boundary_on_source[1]));
    let high = source_range
        .0
        .max(source_range.1)
        .min(boundary_on_source[0].max(boundary_on_source[1]));
    if !low.is_finite()
        || !high.is_finite()
        || high <= low
        || (high - low) / (source_range.1 - source_range.0).abs() <= tolerance
        || source_length * (high - low) <= tolerance
    {
        return AnalyticSpatialOverlap::Rejected;
    }
    let first = if source_range.1 >= source_range.0 {
        (low, high)
    } else {
        (high, low)
    };
    let boundary_denominator = boundary_direction.dot(boundary_direction);
    let second = [first.0, first.1].map(|parameter| {
        let point = source_start + source_direction * parameter;
        (point - boundary_start).dot(boundary_direction) / boundary_denominator
    });
    if (second[1] - second[0]).abs() / (boundary_range.1 - boundary_range.0).abs()
        <= tolerance
    {
        return AnalyticSpatialOverlap::Rejected;
    }
    let overlap = ParameterCurveOverlap {
        first,
        second: (second[0], second[1]),
        reversed: (first.1 - first.0).signum() != (second[1] - second[0]).signum(),
    };
    AnalyticSpatialOverlap::Certified(overlap)
}

fn affine_spatial_line(
    curve: &CurveGeometry,
) -> Option<(rcmg_core::XYZ<f32>, rcmg_core::XYZ<f32>)> {
    match curve {
        CurveGeometry::Line { start, end } => Some((*start, *end)),
        CurveGeometry::Nurbs(nurbs)
            if nurbs.degree() == 1
                && nurbs.control_points().len() == 2
                && nurbs.weights().len() == 2
                && nurbs
                    .weights()
                    .iter()
                    .all(|weight| weight.is_finite() && *weight > 0.0)
                && (nurbs.weights()[0] - nurbs.weights()[1]).abs()
                    <= f32::EPSILON
                        * nurbs.weights()[0]
                            .abs()
                            .max(nurbs.weights()[1].abs())
                            .max(1.0) =>
        {
            Some((nurbs.control_points()[0], nurbs.control_points()[1]))
        }
        _ => None,
    }
}

pub(super) fn diagnose_whole_boundary_overlap_candidate(
    context: WholeBoundaryOverlapContext<'_>,
) -> Result<WholeBoundaryOverlapProbe, crate::FaceFragmentLineageError> {
    let WholeBoundaryOverlapContext {
        topology,
        edge,
        source_curve,
        source_pcurve: source,
        source_range,
        boundary,
        period,
        options,
    } = context;
    let mut parameter = analyze_parameter_overlap(
        source,
        source_range,
        &boundary.curve,
        boundary.parameter_range,
        period,
        options.parameter_tolerance,
    );
    let boundary_edge = topology
        .edges
        .get(boundary.edge_id.0)
        .ok_or(crate::FaceFragmentLineageError::InvalidInput)?;
    if parameter.overlap.is_none()
        && let Some(overlap) = super::spatial_parameter_overlap::recover_containment_overlap(
            source_curve,
            source_range,
            &boundary_edge.curve,
            boundary.parameter_range,
            options.geometric_tolerance,
        )
    {
        parameter.overlap = Some(overlap);
        parameter.failure_rule =
            WholeBoundaryOverlapFailureRule::UnsupportedSpatialCurveCombination;
    }
    let mut diagnostic = base_diagnostic(
        edge,
        source_curve,
        source,
        source_range,
        boundary,
        &boundary_edge.curve,
        period,
        parameter.failure_rule,
    );
    diagnostic.seam_shift_bits = parameter.seam_shift_bits;
    diagnostic.boundary_endpoint_bits = parameter
        .overlap
        .map(|overlap| [overlap.second.0.to_bits(), overlap.second.1.to_bits()]);
    diagnostic.max_parameter_residual_bits = parameter.max_residual_bits;
    diagnostic.tangent_parallelism_bits = parameter.minimum_alignment_bits;
    diagnostic.source_max_deviation_bits = parameter.source_deviation_bits;
    diagnostic.boundary_max_deviation_bits = parameter.boundary_deviation_bits;

    let Some(overlap) = parameter.overlap else {
        return Ok(WholeBoundaryOverlapProbe {
            diagnostic,
            certified_overlap: None,
        });
    };
    let spatial = certify_spatial_mapping(
        source_curve,
        overlap.first,
        &boundary_edge.curve,
        overlap.second,
        overlap.reversed,
        options.geometric_tolerance,
    );
    diagnostic.max_geometric_residual_bits = spatial.max_residual_bits;
    if !spatial.certified {
        diagnostic.failure_rule = spatial.failure_rule;
    }
    Ok(WholeBoundaryOverlapProbe {
        diagnostic,
        certified_overlap: spatial.certified.then_some(overlap),
    })
}

/// 参数域已确认重合，但三维解析区间拒绝复用时保留准确的空间失败规则。
pub(super) fn diagnose_spatial_overlap_rejection(
    context: WholeBoundaryOverlapContext<'_>,
    overlap: ParameterCurveOverlap,
) -> Result<WholeBoundaryOverlapCandidateDiagnostics, crate::FaceFragmentLineageError> {
    let boundary_edge = context
        .topology
        .edges
        .get(context.boundary.edge_id.0)
        .ok_or(crate::FaceFragmentLineageError::InvalidInput)?;
    let spatial = certify_spatial_mapping(
        context.source_curve,
        overlap.first,
        &boundary_edge.curve,
        overlap.second,
        overlap.reversed,
        context.options.geometric_tolerance,
    );
    let mut diagnostic = base_diagnostic(
        context.edge,
        context.source_curve,
        context.source_pcurve,
        context.source_range,
        context.boundary,
        &boundary_edge.curve,
        context.period,
        spatial.failure_rule,
    );
    diagnostic.boundary_endpoint_bits = Some([
        overlap.second.0.to_bits(),
        overlap.second.1.to_bits(),
    ]);
    diagnostic.max_geometric_residual_bits = spatial.max_residual_bits;
    Ok(diagnostic)
}

struct ParameterOverlapAnalysis {
    overlap: Option<ParameterCurveOverlap>,
    seam_shift_bits: Option<u32>,
    max_residual_bits: Option<u32>,
    minimum_alignment_bits: Option<u32>,
    source_deviation_bits: Option<u32>,
    boundary_deviation_bits: Option<u32>,
    failure_rule: WholeBoundaryOverlapFailureRule,
}

fn analyze_parameter_overlap(
    source: &ParametricCurve2D,
    source_range: (f32, f32),
    boundary: &ParametricCurve2D,
    boundary_range: (f32, f32),
    period: f32,
    tolerance: f32,
) -> ParameterOverlapAnalysis {
    match certify_nurbs_ellipse_overlap(
        source,
        source_range,
        boundary,
        boundary_range,
        tolerance,
    ) {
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

struct SpatialCertificateAnalysis {
    certified: bool,
    max_residual_bits: Option<u32>,
    failure_rule: WholeBoundaryOverlapFailureRule,
}

fn certify_spatial_mapping(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    expected_reversed: bool,
    tolerance: f32,
) -> SpatialCertificateAnalysis {
    if matches!(source, CurveGeometry::CircularArc { .. })
        && matches!(boundary, CurveGeometry::CircularArc { .. })
    {
        return match certify_circular_arc_overlap(
            source,
            source_range,
            boundary,
            boundary_range,
            tolerance,
        ) {
            Ok(certificate) if certificate.reversed == expected_reversed => {
                SpatialCertificateAnalysis {
                    certified: true,
                    max_residual_bits: Some(certificate.maximum_error_bound.to_bits()),
                    failure_rule: WholeBoundaryOverlapFailureRule::ParameterOverlapNotCertified,
                }
            }
            Ok(certificate) => SpatialCertificateAnalysis {
                certified: false,
                max_residual_bits: Some(certificate.maximum_error_bound.to_bits()),
                failure_rule:
                    WholeBoundaryOverlapFailureRule::CircularArcParameterDirectionMismatch,
            },
            Err(failure) => SpatialCertificateAnalysis {
                certified: false,
                max_residual_bits: failure
                    .maximum_error_bound
                    .is_finite()
                    .then_some(failure.maximum_error_bound.to_bits()),
                failure_rule: match failure.rule {
                    CircularArcCertificateFailureRule::UnsupportedCurveCombination => {
                        WholeBoundaryOverlapFailureRule::UnsupportedSpatialCurveCombination
                    }
                    CircularArcCertificateFailureRule::InvalidGeometry => {
                        WholeBoundaryOverlapFailureRule::InvalidCircularArcGeometry
                    }
                    CircularArcCertificateFailureRule::DeclaredRangeMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcDeclaredRangeMismatch
                    }
                    CircularArcCertificateFailureRule::SupportMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcSupportMismatch
                    }
                    CircularArcCertificateFailureRule::SweepMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcSweepMismatch
                    }
                    CircularArcCertificateFailureRule::PhaseMismatch => {
                        WholeBoundaryOverlapFailureRule::CircularArcPhaseMismatch
                    }
                },
            },
        };
    }
    let bounded = match (source, boundary) {
        (CurveGeometry::Nurbs(nurbs), CurveGeometry::CircularArc { .. }) => {
            certify_nurbs_circular_arc(
                nurbs,
                source_range,
                boundary,
                boundary_range,
                expected_reversed,
                tolerance,
            )
        }
        (CurveGeometry::CircularArc { .. }, CurveGeometry::Nurbs(nurbs)) => {
            certify_nurbs_circular_arc(
                nurbs,
                boundary_range,
                source,
                source_range,
                expected_reversed,
                tolerance,
            )
        }
        _ => BoundedSpatialCertificate::Unsupported,
    };
    match bounded {
        BoundedSpatialCertificate::Certified(maximum) => {
            return SpatialCertificateAnalysis {
                certified: true,
                max_residual_bits: Some(maximum.to_bits()),
                failure_rule: WholeBoundaryOverlapFailureRule::ParameterOverlapNotCertified,
            };
        }
        BoundedSpatialCertificate::Rejected(maximum) => {
            return SpatialCertificateAnalysis {
                certified: false,
                max_residual_bits: Some(maximum.to_bits()),
                failure_rule: WholeBoundaryOverlapFailureRule::SpatialCurveMismatch,
            };
        }
        BoundedSpatialCertificate::Unsupported => {}
    }
    if !matches!(source, CurveGeometry::Line { .. })
        || !matches!(boundary, CurveGeometry::Line { .. })
    {
        return SpatialCertificateAnalysis {
            certified: false,
            max_residual_bits: None,
            failure_rule: WholeBoundaryOverlapFailureRule::UnsupportedSpatialCurveCombination,
        };
    }
    let source_points = [
        rcmg_topo::evaluate_curve(source, source_range.0),
        rcmg_topo::evaluate_curve(source, source_range.1),
    ];
    let boundary_points = [
        rcmg_topo::evaluate_curve(boundary, boundary_range.0),
        rcmg_topo::evaluate_curve(boundary, boundary_range.1),
    ];
    let source_extent = (source_points[1] - source_points[0]).length();
    let boundary_extent = (boundary_points[1] - boundary_points[0]).length();
    let maximum_residual = (source_points[0] - boundary_points[0])
        .length()
        .max((source_points[1] - boundary_points[1]).length());
    let certified =
        source_extent > tolerance && boundary_extent > tolerance && maximum_residual <= tolerance;
    SpatialCertificateAnalysis {
        certified,
        max_residual_bits: Some(maximum_residual.to_bits()),
        failure_rule: if certified {
            WholeBoundaryOverlapFailureRule::ParameterOverlapNotCertified
        } else {
            WholeBoundaryOverlapFailureRule::SpatialCurveMismatch
        },
    }
}

/// 仅当两个空间区间拥有同一解析支撑并通过方向、端点与误差证书时才允许复用。
///
/// 参数域中的短曲线可能在容差内近似共线，但这不足以证明空间拓扑共边；
/// 该入口供所有边界复用路径共享，避免近切触区间触发反复细分。
pub(super) fn spatial_overlap_certified(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    expected_reversed: bool,
    tolerance: f32,
) -> bool {
    match analytic_spatial_overlap(source, source_range, boundary, boundary_range, tolerance) {
        AnalyticSpatialOverlap::Certified(overlap) => {
            return overlap.reversed == expected_reversed;
        }
        AnalyticSpatialOverlap::Rejected => return false,
        AnalyticSpatialOverlap::Unsupported => {
            if super::spatial_parameter_overlap::containment_overlap_certified(
                source,
                source_range,
                boundary,
                boundary_range,
                expected_reversed,
                tolerance,
            ) {
                return true;
            }
        }
    }
    certify_spatial_mapping(
        source,
        source_range,
        boundary,
        boundary_range,
        expected_reversed,
        tolerance,
    )
    .certified
}

fn parameter_failure(
    source: &ParametricCurve2D,
    boundary: &ParametricCurve2D,
    rule: WholeBoundaryOverlapFailureRule,
) -> ParameterOverlapAnalysis {
    ParameterOverlapAnalysis {
        overlap: None,
        seam_shift_bits: None,
        max_residual_bits: None,
        minimum_alignment_bits: None,
        source_deviation_bits: deviation(source).map(f32::to_bits),
        boundary_deviation_bits: deviation(boundary).map(f32::to_bits),
        failure_rule: rule,
    }
}

fn deviation(curve: &ParametricCurve2D) -> Option<f32> {
    match curve {
        ParametricCurve2D::Line { .. } => Some(0.0),
        ParametricCurve2D::AdaptivePolyline { max_deviation, .. } => Some(*max_deviation),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn base_diagnostic(
    edge: &ExactIntersectionEdge,
    source_spatial_curve: &CurveGeometry,
    source: &ParametricCurve2D,
    source_range: (f32, f32),
    boundary: &BoundaryOccurrence,
    boundary_spatial_curve: &CurveGeometry,
    period: f32,
    failure_rule: WholeBoundaryOverlapFailureRule,
) -> WholeBoundaryOverlapCandidateDiagnostics {
    WholeBoundaryOverlapCandidateDiagnostics {
        graph_edge: edge.id,
        parent_edge: edge.parent_edge,
        strand_id: edge.strand_id,
        source_name: edge.source_name.clone(),
        leaf_face: boundary.leaf_face,
        brep_edge: boundary.edge_id,
        source_kind: ParametricCurve2DKind::of(source),
        boundary_kind: ParametricCurve2DKind::of(&boundary.curve),
        source_spatial_kind: curve_kind(source_spatial_curve),
        boundary_spatial_kind: curve_kind(boundary_spatial_curve),
        source_ellipse_frame_bits: ellipse_frame_bits(source),
        boundary_ellipse_frame_bits: ellipse_frame_bits(&boundary.curve),
        source_range_bits: [source_range.0.to_bits(), source_range.1.to_bits()],
        boundary_range_bits: [
            boundary.parameter_range.0.to_bits(),
            boundary.parameter_range.1.to_bits(),
        ],
        period_bits: period.to_bits(),
        seam_shift_bits: None,
        boundary_endpoint_bits: None,
        max_parameter_residual_bits: None,
        max_geometric_residual_bits: None,
        tangent_parallelism_bits: None,
        source_max_deviation_bits: deviation(source).map(f32::to_bits),
        boundary_max_deviation_bits: deviation(&boundary.curve).map(f32::to_bits),
        failure_rule,
    }
}

fn ellipse_frame_bits(curve: &ParametricCurve2D) -> Option<[u32; 6]> {
    let ParametricCurve2D::EllipseArc {
        center,
        axis_u,
        axis_v,
    } = curve
    else {
        return None;
    };
    Some([
        center[0].to_bits(),
        center[1].to_bits(),
        axis_u[0].to_bits(),
        axis_u[1].to_bits(),
        axis_v[0].to_bits(),
        axis_v[1].to_bits(),
    ])
}

fn periodic_shift(value: f32, reference: f32, period: f32) -> f32 {
    if period.is_finite() && period > 0.0 {
        ((reference - value) / period).round() * period
    } else {
        0.0
    }
}

fn lerp(range: (f32, f32), fraction: f32) -> f32 {
    range.0 + (range.1 - range.0) * fraction
}

fn add(first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
    [first[0] + second[0], first[1] + second[1]]
}

fn subtract(first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
    [first[0] - second[0], first[1] - second[1]]
}

fn scale(value: [f32; 2], scalar: f32) -> [f32; 2] {
    [value[0] * scalar, value[1] * scalar]
}

fn dot(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[0] + first[1] * second[1]
}

fn length(value: [f32; 2]) -> f32 {
    value[0].hypot(value[1])
}

fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    length(subtract(first, second))
}

#[cfg(test)]
mod tests {
    use rcmg_core::XYZ;
    use rcmg_topo::{CurveGeometry, ParametricCurve2D};

    use super::{analyze_parameter_overlap, certify_spatial_mapping};
    use crate::exact_face_fragment_lineage::WholeBoundaryOverlapFailureRule;

    #[test]
    fn short_certified_polyline_maps_monotonically_into_a_long_line() {
        let start = 6.190_843_f32;
        let end = f32::from_bits(start.to_bits() + 4);
        let source = ParametricCurve2D::AdaptivePolyline {
            parameters: alloc::vec![start, end],
            points: alloc::vec![[0.25, 0.0], [0.75, 0.0]],
            max_deviation: 1.0e-8,
        };
        let boundary = ParametricCurve2D::Line {
            origin: [0.0, 0.0],
            direction: [1.0, 0.0],
        };

        let analysis =
            analyze_parameter_overlap(&source, (start, end), &boundary, (0.0, 1.0), 0.0, 1.0e-7);
        let overlap = analysis
            .overlap
            .expect("严格单调且误差证书合格的短段应通过");
        assert_eq!(overlap.first, (start, end));
        assert_eq!(overlap.second, (0.25, 0.75));
    }

    #[test]
    fn hidden_polyline_spike_between_nine_uniform_samples_is_rejected() {
        let mut parameters = alloc::vec![0.0_f32];
        let mut points = alloc::vec![[0.0_f32, 0.0_f32]];
        parameters.push(0.0625);
        points.push([0.0625, 1.0]);
        for index in 1..=8 {
            let parameter = index as f32 / 8.0;
            parameters.push(parameter);
            points.push([parameter, 0.0]);
        }
        let source = ParametricCurve2D::AdaptivePolyline {
            parameters,
            points,
            max_deviation: 1.0e-8,
        };
        let boundary = ParametricCurve2D::Line {
            origin: [0.0, 0.0],
            direction: [1.0, 0.0],
        };

        let analysis =
            analyze_parameter_overlap(&source, (0.0, 1.0), &boundary, (0.0, 1.0), 0.0, 1.0e-6);
        assert!(analysis.overlap.is_none());
        assert_eq!(
            analysis.failure_rule,
            WholeBoundaryOverlapFailureRule::DeviationBudgetExceeded
        );
    }

    #[test]
    fn circular_arc_spatial_direction_matching_parameter_overlap_is_certified() {
        let (source, boundary) = oppositely_parameterized_arcs();

        let analysis =
            certify_spatial_mapping(&source, (0.2, 1.4), &boundary, (-0.2, -1.4), true, 1.0e-6);

        assert!(analysis.certified);
    }

    #[test]
    fn circular_arc_spatial_direction_conflicting_with_parameter_overlap_is_rejected() {
        let (source, boundary) = oppositely_parameterized_arcs();

        let analysis =
            certify_spatial_mapping(&source, (0.2, 1.4), &boundary, (-0.2, -1.4), false, 1.0e-6);

        assert!(!analysis.certified);
        assert_eq!(
            analysis.failure_rule,
            WholeBoundaryOverlapFailureRule::CircularArcParameterDirectionMismatch
        );
    }

    fn oppositely_parameterized_arcs() -> (CurveGeometry, CurveGeometry) {
        let source = CurveGeometry::CircularArc {
            center: XYZ::new(0.0, 0.0, 0.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 4.0,
            start_angle: 0.2,
            end_angle: 1.4,
        };
        let boundary = CurveGeometry::CircularArc {
            center: XYZ::new(0.0, 0.0, 0.0),
            normal: XYZ::new(0.0, 0.0, -1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 4.0,
            start_angle: -1.4,
            end_angle: -0.2,
        };
        (source, boundary)
    }
}
