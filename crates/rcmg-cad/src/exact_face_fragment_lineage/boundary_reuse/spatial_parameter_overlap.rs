//! 跨空间曲线表示的包含区间参数恢复。

extern crate alloc;

mod angular;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, evaluate_curve};

use super::{
    curve_overlap::ParameterCurveOverlap,
    spatial_overlap_certificate::{BoundedSpatialCertificate, certify_nurbs_circular_arc},
};
use crate::exact_bounded_scalar_roots::{curve_breakpoints, sampled_arg_minimum};

const MAX_SAMPLE_INTERVALS: usize = 32_768;

/// 恢复“一条有界曲线完整包含于另一条曲线区间”的非线性参数对应。
pub(super) fn recover_containment_overlap(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    tolerance: f32,
) -> Option<ParameterCurveOverlap> {
    if !supported_pair(source, boundary) || !valid_range(source_range) || !valid_range(boundary_range)
    {
        return None;
    }
    trace_recovery_stage("entry", source, source_range, boundary, boundary_range, None);
    let partial = match (source, boundary) {
        (source, boundary) if is_arc(source) && is_arc(boundary) => {
            recover_arc_arc_overlap(source, source_range, boundary, boundary_range, tolerance)
        }
        (source, CurveGeometry::Nurbs(_)) if is_arc(source) => {
            recover_arc_nurbs_overlap(source, source_range, boundary, boundary_range, tolerance)
        }
        (CurveGeometry::Nurbs(_), boundary) if is_arc(boundary) => {
            recover_arc_nurbs_overlap(boundary, boundary_range, source, source_range, tolerance).map(
                |overlap| ParameterCurveOverlap {
                    first: overlap.second,
                    second: overlap.first,
                    reversed: overlap.reversed,
                },
            )
        }
        _ => None,
    };
    if partial.is_some() {
        return partial;
    }
    recover_first_contained(source, source_range, boundary, boundary_range, tolerance).or_else(|| {
        recover_first_contained(boundary, boundary_range, source, source_range, tolerance).map(
            |overlap| ParameterCurveOverlap {
                first: overlap.second,
                second: overlap.first,
                reversed: overlap.reversed,
            },
        )
    })
}

/// 认证调用方给出的两个圆弧区间正是空间恢复器得到的完整公共区间。
///
/// 该入口供后置三维防线复核，避免仅凭“存在某段公共区间”错误放行更大的区间。
pub(super) fn containment_overlap_certified(
    source: &CurveGeometry,
    source_range: (f32, f32),
    boundary: &CurveGeometry,
    boundary_range: (f32, f32),
    expected_reversed: bool,
    tolerance: f32,
) -> bool {
    if !is_arc(source) || !is_arc(boundary) {
        return false;
    }
    let Some(recovered) = recover_containment_overlap(
        source,
        source_range,
        boundary,
        boundary_range,
        tolerance,
    ) else {
        return false;
    };
    if recovered.reversed != expected_reversed {
        return false;
    }
    range_mapping_matches(source, source_range, recovered.first, tolerance)
        && range_mapping_matches(boundary, boundary_range, recovered.second, tolerance)
}

fn range_mapping_matches(
    curve: &CurveGeometry,
    expected: (f32, f32),
    recovered: (f32, f32),
    tolerance: f32,
) -> bool {
    [0.0_f32, 0.25, 0.5, 0.75, 1.0]
        .into_iter()
        .all(|fraction| {
            let expected_point = evaluate_curve(
                curve,
                expected.0 + (expected.1 - expected.0) * fraction,
            );
            let recovered_point = evaluate_curve(
                curve,
                recovered.0 + (recovered.1 - recovered.0) * fraction,
            );
            (expected_point - recovered_point).length()
                <= scaled_tolerance(tolerance, expected_point, recovered_point)
        })
}

/// 在任意圆弧局部坐标系之间恢复解析公共区间。
fn recover_arc_arc_overlap(
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    tolerance: f32,
) -> Option<ParameterCurveOverlap> {
    let first = normalized_arc(first)?;
    let second = normalized_arc(second)?;
    if !same_circle_support(&first, &second, tolerance) {
        return None;
    }
    let Some(second_angular_range) = angular::curve_angular_range(&first, &second, second_range)
    else {
        trace_arc_arc_rejection("angular-range", first_range, second_range, None, None);
        return None;
    };
    let Some(first_overlap) = angular::directed_overlap(first_range, second_angular_range) else {
        trace_arc_arc_rejection(
            "interval-overlap",
            first_range,
            second_range,
            Some(second_angular_range),
            None,
        );
        return None;
    };
    let Some(second_start) = closest_parameter(
        &second,
        second_range,
        evaluate_curve(&first, first_overlap.0),
        tolerance,
    ) else {
        trace_arc_arc_rejection(
            "start-projection",
            first_range,
            second_range,
            Some(second_angular_range),
            Some(first_overlap),
        );
        return None;
    };
    let Some(second_end) = closest_parameter(
        &second,
        second_range,
        evaluate_curve(&first, first_overlap.1),
        tolerance,
    ) else {
        trace_arc_arc_rejection(
            "end-projection",
            first_range,
            second_range,
            Some(second_angular_range),
            Some(first_overlap),
        );
        return None;
    };
    if second_start.to_bits() == second_end.to_bits() {
        return None;
    }
    let reversed = (first_overlap.1 - first_overlap.0).is_sign_negative()
        != (second_end - second_start).is_sign_negative();
    Some(ParameterCurveOverlap {
        first: first_overlap,
        second: (second_start, second_end),
        reversed,
    })
}

fn trace_arc_arc_rejection(
    stage: &str,
    first_range: (f32, f32),
    second_range: (f32, f32),
    second_angular_range: Option<(f32, f32)>,
    first_overlap: Option<(f32, f32)>,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        static TRACE_COUNT: AtomicUsize = AtomicUsize::new(0);
        if TRACE_COUNT.fetch_add(1, Ordering::Relaxed) < 512 {
            eprintln!(
                "RCMG arc overlap rejected: stage={stage}, first={first_range:?}, second={second_range:?}, second_angles={second_angular_range:?}, overlap={first_overlap:?}"
            );
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = (
        stage,
        first_range,
        second_range,
        second_angular_range,
        first_overlap,
    );
}

fn same_circle_support(first: &CurveGeometry, second: &CurveGeometry, tolerance: f32) -> bool {
    let (
        CurveGeometry::CircularArc {
            center: first_center,
            normal: first_normal,
            radius: first_radius,
            ..
        },
        CurveGeometry::CircularArc {
            center: second_center,
            normal: second_normal,
            radius: second_radius,
            ..
        },
    ) = (first, second)
    else {
        return false;
    };
    let Some(first_normal) = normalized(*first_normal) else {
        return false;
    };
    let Some(second_normal) = normalized(*second_normal) else {
        return false;
    };
    let radius_scale = first_radius.abs().max(second_radius.abs()).max(1.0);
    let radial_tolerance = tolerance + radius_scale * f32::EPSILON * 16.0;
    let angular_tolerance = (radial_tolerance / radius_scale).max(f32::EPSILON * 32.0);
    (*first_center - *second_center).length()
        <= scaled_tolerance(tolerance, *first_center, *second_center)
        && (*first_radius - *second_radius).abs() <= radial_tolerance
        && first_normal.cross(second_normal).length() <= angular_tolerance
}

fn recover_arc_nurbs_overlap(
    arc: &CurveGeometry,
    arc_range: (f32, f32),
    nurbs: &CurveGeometry,
    nurbs_range: (f32, f32),
    tolerance: f32,
) -> Option<ParameterCurveOverlap> {
    let normalized_arc = normalized_arc(arc)?;
    let Some(nurbs_angles) = angular::curve_angular_range(&normalized_arc, nurbs, nurbs_range)
    else {
        trace_recovery_stage("angular-range", arc, arc_range, nurbs, nurbs_range, None);
        return None;
    };
    let Some(arc_overlap) = angular::directed_overlap(arc_range, nurbs_angles) else {
        trace_recovery_stage(
            "angular-overlap",
            arc,
            arc_range,
            nurbs,
            nurbs_range,
            Some(nurbs_angles),
        );
        return None;
    };
    let nurbs_start = closest_parameter(
        nurbs,
        nurbs_range,
        evaluate_curve(&normalized_arc, arc_overlap.0),
        tolerance,
    )?;
    let nurbs_end = closest_parameter(
        nurbs,
        nurbs_range,
        evaluate_curve(&normalized_arc, arc_overlap.1),
        tolerance,
    )?;
    if nurbs_start.to_bits() == nurbs_end.to_bits() {
        return None;
    }
    let nurbs_overlap = (nurbs_start, nurbs_end);
    let reversed = (arc_overlap.1 - arc_overlap.0).is_sign_negative()
        != (nurbs_end - nurbs_start).is_sign_negative();
    let certificate = certificate(
        &normalized_arc,
        arc_overlap,
        nurbs,
        nurbs_overlap,
        reversed,
        tolerance,
    );
    let certified = matches!(&certificate, BoundedSpatialCertificate::Certified(_));
    if !certified {
        trace_certificate_rejection(
            &normalized_arc,
            arc_overlap,
            nurbs,
            nurbs_overlap,
            reversed,
            &certificate,
        );
    }
    certified.then_some(ParameterCurveOverlap {
        first: arc_overlap,
        second: nurbs_overlap,
        reversed,
    })
}

fn recover_first_contained(
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    tolerance: f32,
) -> Option<ParameterCurveOverlap> {
    let second_start = closest_parameter(
        second,
        second_range,
        evaluate_curve(first, first_range.0),
        tolerance,
    )?;
    let second_end = closest_parameter(
        second,
        second_range,
        evaluate_curve(first, first_range.1),
        tolerance,
    )?;
    if second_start.to_bits() == second_end.to_bits() {
        return None;
    }
    let second_overlap = (second_start, second_end);
    let reversed = (first_range.1 - first_range.0).is_sign_negative()
        != (second_end - second_start).is_sign_negative();
    let certificate = certificate(first, first_range, second, second_overlap, reversed, tolerance);
    let certified = matches!(&certificate, BoundedSpatialCertificate::Certified(_));
    if !certified {
        trace_certificate_rejection(
            first,
            first_range,
            second,
            second_overlap,
            reversed,
            &certificate,
        );
    }
    certified.then_some(
        ParameterCurveOverlap {
            first: first_range,
            second: second_overlap,
            reversed,
        },
    )
}

fn closest_parameter(
    curve: &CurveGeometry,
    range: (f32, f32),
    point: XYZ<f32>,
    tolerance: f32,
) -> Option<f32> {
    let mut parameters = projection_parameters(curve, range)?;
    let minimum = range.0.min(range.1);
    let maximum = range.0.max(range.1);
    parameters.retain(|parameter| *parameter > minimum && *parameter < maximum);
    parameters.push(minimum);
    parameters.push(maximum);
    parameters.sort_by(f32::total_cmp);
    parameters.dedup_by(|left, right| left.to_bits() == right.to_bits());
    let (parameter, _) = sampled_arg_minimum(
        &parameters,
        |candidate| (evaluate_curve(curve, candidate) - point).length_squared(),
        48,
    )
    .ok()?;
    let projected = evaluate_curve(curve, parameter);
    let residual = (projected - point).length();
    let budget = scaled_tolerance(tolerance, projected, point);
    if residual > budget {
        if residual <= budget * 8.0 {
            trace_projection_rejection(curve, range, parameter, residual, budget);
        }
        return None;
    }
    Some(parameter)
}

fn projection_parameters(curve: &CurveGeometry, range: (f32, f32)) -> Option<Vec<f32>> {
    let breakpoints = curve_breakpoints(curve).ok()?;
    let per_span = match curve {
        CurveGeometry::Nurbs(curve) => curve.degree().clamp(4, 16),
        CurveGeometry::Arc {
            start_angle,
            end_angle,
            ..
        }
        | CurveGeometry::CircularArc {
            start_angle,
            end_angle,
            ..
        } => (((end_angle - start_angle).abs() / (core::f32::consts::PI / 32.0)).ceil()
            as usize)
            .clamp(8, 256),
        _ => 4,
    };
    if breakpoints.len().saturating_sub(1) * per_span > MAX_SAMPLE_INTERVALS {
        return None;
    }
    let minimum = range.0.min(range.1);
    let maximum = range.0.max(range.1);
    let mut parameters = Vec::new();
    for span in breakpoints.windows(2) {
        for step in 0..=per_span {
            let parameter = span[0] + (span[1] - span[0]) * step as f32 / per_span as f32;
            if parameter >= minimum && parameter <= maximum {
                parameters.push(parameter);
            }
        }
    }
    parameters.push(minimum);
    parameters.push(maximum);
    parameters.sort_by(f32::total_cmp);
    parameters.dedup_by(|left, right| left.to_bits() == right.to_bits());
    (parameters.len() >= 2).then_some(parameters)
}

fn certificate(
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    reversed: bool,
    tolerance: f32,
) -> BoundedSpatialCertificate {
    match (first, second) {
        (first, CurveGeometry::Nurbs(nurbs)) if is_arc(first) => {
            let Some(arc) = normalized_arc(first) else {
                return BoundedSpatialCertificate::Unsupported;
            };
            certify_nurbs_circular_arc(
                nurbs,
                second_range,
                &arc,
                first_range,
                reversed,
                tolerance,
            )
        }
        (CurveGeometry::Nurbs(nurbs), second) if is_arc(second) => {
            let Some(arc) = normalized_arc(second) else {
                return BoundedSpatialCertificate::Unsupported;
            };
            certify_nurbs_circular_arc(
                nurbs,
                first_range,
                &arc,
                second_range,
                reversed,
                tolerance,
            )
        }
        _ => BoundedSpatialCertificate::Unsupported,
    }
}

fn supported_pair(first: &CurveGeometry, second: &CurveGeometry) -> bool {
    (is_arc(first) && is_arc(second))
        || (is_arc(first) && matches!(second, CurveGeometry::Nurbs(_)))
        || (matches!(first, CurveGeometry::Nurbs(_)) && is_arc(second))
}

fn is_arc(curve: &CurveGeometry) -> bool {
    matches!(
        curve,
        CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. }
    )
}

fn normalized_arc(curve: &CurveGeometry) -> Option<CurveGeometry> {
    match curve {
        CurveGeometry::CircularArc { .. } => Some(curve.clone()),
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => Some(CurveGeometry::CircularArc {
            center: *center,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        }),
        _ => None,
    }
}

fn valid_range(range: (f32, f32)) -> bool {
    range.0.is_finite() && range.1.is_finite() && range.0 != range.1
}

fn normalized(vector: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = vector.length();
    (length.is_finite() && length > f32::EPSILON).then_some(vector / length)
}

fn scaled_tolerance(tolerance: f32, first: XYZ<f32>, second: XYZ<f32>) -> f32 {
    let scale = first
        .x
        .abs()
        .max(first.y.abs())
        .max(first.z.abs())
        .max(second.x.abs())
        .max(second.y.abs())
        .max(second.z.abs())
        .max(1.0);
    tolerance + scale * f32::EPSILON * 16.0
}

fn trace_projection_rejection(
    curve: &CurveGeometry,
    range: (f32, f32),
    parameter: f32,
    residual: f32,
    budget: f32,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG spatial containment endpoint rejected: curve={:?}, range={range:?}, parameter={parameter:?}, residual={residual:?}, budget={budget:?}",
            crate::exact_brep_diagnostics::curve_kind(curve),
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (curve, range, parameter, residual, budget);
}

fn trace_certificate_rejection(
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    reversed: bool,
    certificate: &BoundedSpatialCertificate,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG spatial containment certificate rejected: first={:?}{first_range:?}, second={:?}{second_range:?}, reversed={reversed}, certificate={certificate:?}",
            crate::exact_brep_diagnostics::curve_kind(first),
            crate::exact_brep_diagnostics::curve_kind(second),
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (first, first_range, second, second_range, reversed, certificate);
}

fn trace_recovery_stage(
    stage: &str,
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    recovered: Option<(f32, f32)>,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        static TRACE_COUNT: AtomicUsize = AtomicUsize::new(0);
        if TRACE_COUNT.fetch_add(1, Ordering::Relaxed) < 64 {
            eprintln!(
                "RCMG spatial containment stage: stage={stage}, first={:?}{first_range:?}, second={:?}{second_range:?}, recovered={recovered:?}",
                crate::exact_brep_diagnostics::curve_kind(first),
                crate::exact_brep_diagnostics::curve_kind(second),
            );
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = (stage, first, first_range, second, second_range, recovered);
}

#[cfg(test)]
mod tests;
