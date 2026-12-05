//! 原空间重叠的圆弧原生支撑与参数包含；保持原资格与预算。
use super::*;

/// 在任意圆弧局部坐标系之间恢复解析公共区间。
pub(super) fn recover_arc_arc_overlap(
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

pub(super) fn same_circle_support(
    first: &CurveGeometry,
    second: &CurveGeometry,
    tolerance: f32,
) -> bool {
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

pub(super) fn is_arc(curve: &CurveGeometry) -> bool {
    matches!(
        curve,
        CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. }
    )
}

pub(super) fn normalized_arc(curve: &CurveGeometry) -> Option<CurveGeometry> {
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
