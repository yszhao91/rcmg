//! 按曲线类型生成可证明的整段边界重合证书与失败诊断。

extern crate alloc;

mod parameter;
mod spatial;
#[cfg(test)]
mod tests;
use parameter::{ParameterOverlapAnalysis, analyze_parameter_overlap};
use spatial::certify_spatial_mapping;

use alloc::vec::Vec;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};

use super::{
    BoundaryOccurrence,
    curve_overlap::{
        CircularArcCertificateFailureRule, ParameterCurveOverlap, certify_circular_arc_overlap,
    },
    parameter_overlap_certificate::{BoundedParameterOverlap, certify_nurbs_ellipse_overlap},
    spatial_overlap_certificate::{BoundedSpatialCertificate, certify_nurbs_circular_arc},
};
use crate::exact_face_fragment_lineage::{
    ParametricCurve2DKind, WholeBoundaryOverlapCandidateDiagnostics,
    WholeBoundaryOverlapFailureRule,
};
use crate::{ExactIntersectionEdge, IntersectionMaterializeOptions};
use rcmg_topo::diagnostics::curve_kind;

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
    if (second[1] - second[0]).abs() / (boundary_range.1 - boundary_range.0).abs() <= tolerance {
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
    diagnostic.boundary_endpoint_bits =
        Some([overlap.second.0.to_bits(), overlap.second.1.to_bits()]);
    diagnostic.max_geometric_residual_bits = spatial.max_residual_bits;
    Ok(diagnostic)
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
