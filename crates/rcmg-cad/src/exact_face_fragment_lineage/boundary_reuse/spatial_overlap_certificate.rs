//! 不同三维曲线表示之间的全区间重合证书。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;

use super::polynomial_bezier_spans::decompose_polynomial_nurbs;
use rcmg_topo::CurveGeometry;

const MAX_CERTIFICATE_DEPTH: usize = 24;

/// 有界空间重合证明结果。
#[derive(Debug)]
pub(super) enum BoundedSpatialCertificate {
    /// 整个参数对应区间的距离上界不超过容差。
    Certified(f32),
    /// 支持该表示组合，但已证明其不重合或无法在深度预算内证明。
    Rejected(f32),
    /// NURBS 不具备当前证明器要求的结构契约。
    Unsupported,
}

/// 认证分段多项式 NURBS 与解析圆弧表示同一条有界空间曲线。
///
/// 当前证明器有意只接收正等权、节点跨度已分解为 Bé塞尔段的 NURBS。
/// 对每个跨度精确截取控制网，并将来源曲线和圆弧各自相对端点弦的
/// 全区间偏差上界相加，因此不会漏掉端点或中点采样之间的隐藏起伏。
pub(super) fn certify_nurbs_circular_arc(
    nurbs: &NurbsCurve<f32>,
    nurbs_range: (f32, f32),
    arc: &CurveGeometry,
    arc_range: (f32, f32),
    expected_reversed: bool,
    tolerance: f32,
) -> BoundedSpatialCertificate {
    let CurveGeometry::CircularArc { radius, .. } = arc else {
        return BoundedSpatialCertificate::Unsupported;
    };
    let nurbs_delta = nurbs_range.1 - nurbs_range.0;
    let arc_delta = arc_range.1 - arc_range.0;
    if !valid_inputs(nurbs_delta, arc_delta, *radius, tolerance) {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!(
                "RCMG spatial overlap invalid inputs: nurbs={nurbs_range:?}, arc={arc_range:?}, radius={radius:?}, tolerance={tolerance:?}"
            );
        }
        return BoundedSpatialCertificate::Rejected(f32::INFINITY);
    }
    let actual_reversed = nurbs_delta.is_sign_negative() != arc_delta.is_sign_negative();
    if actual_reversed != expected_reversed {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!(
                "RCMG spatial overlap direction mismatch: nurbs={nurbs_range:?}, arc={arc_range:?}, expected_reversed={expected_reversed}, actual_reversed={actual_reversed}"
            );
        }
        return BoundedSpatialCertificate::Rejected(f32::INFINITY);
    }
    let Some(spans) = polynomial_bezier_spans(nurbs) else {
        return BoundedSpatialCertificate::Unsupported;
    };
    let minimum = nurbs_range.0.min(nurbs_range.1);
    let maximum = nurbs_range.0.max(nurbs_range.1);
    let mut covered = 0.0_f32;
    let mut maximum_bound = 0.0_f64;
    let mut spans = spans
        .into_iter()
        .filter(|span| span.end > minimum && span.start < maximum)
        .collect::<Vec<_>>();
    if nurbs_delta < 0.0 {
        spans.reverse();
    }
    let mut boundary_cursor = arc_range.0 as f64;
    for span in spans {
        let start = span.start.max(minimum);
        let end = span.end.min(maximum);
        if end <= start {
            continue;
        }
        let (oriented_start, oriented_end) = if nurbs_delta > 0.0 {
            (start, end)
        } else {
            (end, start)
        };
        let local_start = (oriented_start - span.start) / (span.end - span.start);
        let local_end = (oriented_end - span.start) / (span.end - span.start);
        let Some(controls) = restrict_bezier(&span.controls, local_start, local_end) else {
            return BoundedSpatialCertificate::Unsupported;
        };
        let boundary_start = boundary_cursor;
        let boundary_end = if oriented_end.to_bits() == nurbs_range.1.to_bits() {
            arc_range.1 as f64
        } else {
            let Some(parameter) = circular_arc_parameter(
                arc,
                controls[controls.len() - 1],
                (arc_range.0 as f64, arc_range.1 as f64),
            ) else {
                #[cfg(feature = "std")]
                if crate::exact_boolean_trace::enabled() {
                    eprintln!(
                        "RCMG spatial overlap arc parameter recovery failed: nurbs={nurbs_range:?}, arc={arc_range:?}, span=({:?}, {:?}), endpoint={:?}",
                        span.start,
                        span.end,
                        controls[controls.len() - 1],
                    );
                }
                return BoundedSpatialCertificate::Rejected(f32::INFINITY);
            };
            parameter
        };
        match certify_bezier_arc_segment(
            &controls,
            arc,
            (boundary_start, boundary_end),
            *radius as f64,
            tolerance as f64,
            0,
        ) {
            BoundedSpatialCertificate::Certified(bound) => {
                maximum_bound = maximum_bound.max(bound as f64);
            }
            outcome => return outcome,
        }
        boundary_cursor = boundary_end;
        covered += end - start;
    }
    let required = maximum - minimum;
    let coverage_roundoff = f32::EPSILON * maximum.abs().max(minimum.abs()).max(1.0) * 8.0;
    let boundary_coverage = (boundary_cursor - arc_range.1 as f64).abs();
    if (covered - required).abs() > coverage_roundoff
        || boundary_coverage > f64::EPSILON * (arc_range.1 as f64).abs().max(1.0) * 8.0
    {
        BoundedSpatialCertificate::Unsupported
    } else {
        BoundedSpatialCertificate::Certified(maximum_bound as f32)
    }
}

fn polynomial_bezier_spans(
    curve: &NurbsCurve<f32>,
) -> Option<Vec<super::polynomial_bezier_spans::PolynomialBezierSpan<3>>> {
    let controls = curve
        .control_points()
        .iter()
        .map(|point| [point.x, point.y, point.z])
        .collect::<Vec<_>>();
    decompose_polynomial_nurbs(
        curve.degree(),
        &controls,
        curve.weights(),
        curve.knots(),
    )
}

fn restrict_bezier(
    controls: &[[f64; 3]],
    start: f32,
    end: f32,
) -> Option<Vec<[f64; 3]>> {
    if controls.len() < 2
        || !start.is_finite()
        || !end.is_finite()
        || !(0.0..=1.0).contains(&start)
        || !(0.0..=1.0).contains(&end)
        || start == end
    {
        return None;
    }
    if start > end {
        let mut reversed = restrict_bezier(controls, end, start)?;
        reversed.reverse();
        return Some(reversed);
    }
    let (left, _) = split_bezier(controls, end as f64);
    if start == 0.0 {
        return Some(left);
    }
    let (_, segment) = split_bezier(&left, (start / end) as f64);
    Some(segment)
}

fn split_bezier(controls: &[[f64; 3]], parameter: f64) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
    let mut work = controls.to_vec();
    let mut left = Vec::with_capacity(controls.len());
    let mut right = Vec::with_capacity(controls.len());
    left.push(work[0]);
    right.push(work[work.len() - 1]);
    for count in (1..controls.len()).rev() {
        for index in 0..count {
            work[index] = point_lerp(work[index], work[index + 1], parameter);
        }
        left.push(work[0]);
        right.push(work[count - 1]);
    }
    right.reverse();
    (left, right)
}

fn certify_bezier_arc_segment(
    controls: &[[f64; 3]],
    arc: &CurveGeometry,
    arc_range: (f64, f64),
    radius: f64,
    tolerance: f64,
    depth: usize,
) -> BoundedSpatialCertificate {
    let source_start = controls[0];
    let source_end = controls[controls.len() - 1];
    let Some(arc_start) = circular_arc_point(arc, arc_range.0) else {
        return BoundedSpatialCertificate::Unsupported;
    };
    let Some(arc_end) = circular_arc_point(arc, arc_range.1) else {
        return BoundedSpatialCertificate::Unsupported;
    };
    let endpoint_residual = point_distance(source_start, arc_start)
        .max(point_distance(source_end, arc_end));
    let roundoff_budget = coordinate_roundoff_budget(&[
        source_start,
        source_end,
        arc_start,
        arc_end,
    ]);
    let admissible = tolerance + roundoff_budget;
    if !endpoint_residual.is_finite() || endpoint_residual > admissible {
        return BoundedSpatialCertificate::Rejected(endpoint_residual as f32);
    }
    let bound = if controls.len() == 4 {
        cubic_arc_deviation_bound(controls, arc, arc_range, radius)
            .unwrap_or(f64::INFINITY)
    } else {
        endpoint_residual
            + bezier_chord_deviation(controls)
            + circular_arc_chord_deviation(radius, arc_range.1 - arc_range.0)
    };
    if bound <= admissible {
        return BoundedSpatialCertificate::Certified(bound as f32);
    }
    if depth >= MAX_CERTIFICATE_DEPTH {
        return BoundedSpatialCertificate::Rejected(bound as f32);
    }
    let (left, right) = split_bezier(controls, 0.5);
    let Some(middle) = circular_arc_parameter(arc, left[left.len() - 1], arc_range) else {
        return BoundedSpatialCertificate::Rejected(bound as f32);
    };
    let first = certify_bezier_arc_segment(
        &left,
        arc,
        (arc_range.0, middle),
        radius,
        tolerance,
        depth + 1,
    );
    let BoundedSpatialCertificate::Certified(first_bound) = first else {
        return first;
    };
    match certify_bezier_arc_segment(
        &right,
        arc,
        (middle, arc_range.1),
        radius,
        tolerance,
        depth + 1,
    ) {
        BoundedSpatialCertificate::Certified(second_bound) => {
            BoundedSpatialCertificate::Certified(first_bound.max(second_bound))
        }
        outcome => outcome,
    }
}

fn cubic_arc_deviation_bound(
    controls: &[[f64; 3]],
    arc: &CurveGeometry,
    range: (f64, f64),
    radius: f64,
) -> Option<f64> {
    let delta = range.1 - range.0;
    let start = circular_arc_point(arc, range.0)?;
    let end = circular_arc_point(arc, range.1)?;
    let start_derivative = circular_arc_derivative(arc, range.0)?;
    let end_derivative = circular_arc_derivative(arc, range.1)?;
    let reference = [
        start,
        point_add(start, point_scale(start_derivative, delta / 3.0)),
        point_add(end, point_scale(end_derivative, -delta / 3.0)),
        end,
    ];
    let control_difference = controls
        .iter()
        .zip(reference)
        .map(|(source, target)| point_distance(*source, target))
        .fold(0.0, f64::max);
    Some(control_difference + radius * delta.abs().powi(4) / 384.0)
}

/// 两次 de Casteljau 插值、圆弧求值及距离运算共享的坐标舍入预算。
/// 该预算随数值量级而不是用户容差增长，避免大坐标下把表示误差误判为几何偏差。
fn coordinate_roundoff_budget(points: &[[f64; 3]]) -> f64 {
    let scale = points
        .iter()
        .flat_map(|point| point.iter().map(|coordinate| coordinate.abs()))
        .fold(1.0_f64, f64::max);
    scale * f32::EPSILON as f64 * 4.0
}

fn bezier_chord_deviation(controls: &[[f64; 3]]) -> f64 {
    let degree = (controls.len() - 1) as f64;
    let start = controls[0];
    let end = controls[controls.len() - 1];
    controls
        .iter()
        .enumerate()
        .map(|(index, control)| {
            let parameter = index as f64 / degree;
            point_distance(*control, point_lerp(start, end, parameter))
        })
        .fold(0.0, f64::max)
}

fn circular_arc_chord_deviation(radius: f64, sweep: f64) -> f64 {
    let angle = sweep.abs();
    if angle >= core::f64::consts::TAU {
        2.0 * radius
    } else {
        radius * (1.0 - (angle * 0.5).cos())
    }
}

fn circular_arc_point(curve: &CurveGeometry, parameter: f64) -> Option<[f64; 3]> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        ..
    } = curve
    else {
        return None;
    };
    let x = normalized(point64(*reference_direction))?;
    let n = normalized(point64(*normal))?;
    let y = normalized(point_cross(n, x))?;
    let center = point64(*center);
    let cosine = parameter.cos() * *radius as f64;
    let sine = parameter.sin() * *radius as f64;
    Some([
        center[0] + x[0] * cosine + y[0] * sine,
        center[1] + x[1] * cosine + y[1] * sine,
        center[2] + x[2] * cosine + y[2] * sine,
    ])
}

/// 将来源分裂点投影到圆弧参数，并按当前有向区间完成周期提升。
fn circular_arc_parameter(
    curve: &CurveGeometry,
    point: [f64; 3],
    range: (f64, f64),
) -> Option<f64> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        ..
    } = curve
    else {
        return None;
    };
    let x = normalized(point64(*reference_direction))?;
    let n = normalized(point64(*normal))?;
    let y = normalized(point_cross(n, x))?;
    let center = point64(*center);
    let delta = [
        point[0] - center[0],
        point[1] - center[1],
        point[2] - center[2],
    ];
    let raw = point_dot(delta, y).atan2(point_dot(delta, x));
    let expected = (range.0 + range.1) * 0.5;
    let lifted = raw
        + ((expected - raw) / core::f64::consts::TAU).round() * core::f64::consts::TAU;
    let minimum = range.0.min(range.1);
    let maximum = range.0.max(range.1);
    (lifted > minimum && lifted < maximum).then_some(lifted)
}

fn circular_arc_derivative(curve: &CurveGeometry, parameter: f64) -> Option<[f64; 3]> {
    let CurveGeometry::CircularArc {
        normal,
        reference_direction,
        radius,
        ..
    } = curve
    else {
        return None;
    };
    let x = normalized(point64(*reference_direction))?;
    let n = normalized(point64(*normal))?;
    let y = normalized(point_cross(n, x))?;
    let sine = parameter.sin() * *radius as f64;
    let cosine = parameter.cos() * *radius as f64;
    Some([
        -x[0] * sine + y[0] * cosine,
        -x[1] * sine + y[1] * cosine,
        -x[2] * sine + y[2] * cosine,
    ])
}

fn normalized(value: [f64; 3]) -> Option<[f64; 3]> {
    let length = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
    (length.is_finite() && length > f64::EPSILON)
        .then(|| [value[0] / length, value[1] / length, value[2] / length])
}

fn point64(value: XYZ<f32>) -> [f64; 3] {
    [value.x as f64, value.y as f64, value.z as f64]
}

fn point_lerp(first: [f64; 3], second: [f64; 3], parameter: f64) -> [f64; 3] {
    [
        first[0] * (1.0 - parameter) + second[0] * parameter,
        first[1] * (1.0 - parameter) + second[1] * parameter,
        first[2] * (1.0 - parameter) + second[2] * parameter,
    ]
}

fn point_add(first: [f64; 3], second: [f64; 3]) -> [f64; 3] {
    [first[0] + second[0], first[1] + second[1], first[2] + second[2]]
}

fn point_scale(value: [f64; 3], factor: f64) -> [f64; 3] {
    [value[0] * factor, value[1] * factor, value[2] * factor]
}

fn point_distance(first: [f64; 3], second: [f64; 3]) -> f64 {
    let x = first[0] - second[0];
    let y = first[1] - second[1];
    let z = first[2] - second[2];
    (x * x + y * y + z * z).sqrt()
}

fn point_cross(first: [f64; 3], second: [f64; 3]) -> [f64; 3] {
    [
        first[1] * second[2] - first[2] * second[1],
        first[2] * second[0] - first[0] * second[2],
        first[0] * second[1] - first[1] * second[0],
    ]
}

fn point_dot(first: [f64; 3], second: [f64; 3]) -> f64 {
    first[0] * second[0] + first[1] * second[1] + first[2] * second[2]
}

fn valid_inputs(source_delta: f32, arc_delta: f32, radius: f32, tolerance: f32) -> bool {
    source_delta.is_finite()
        && source_delta != 0.0
        && arc_delta.is_finite()
        && arc_delta != 0.0
        && radius.is_finite()
        && radius > 0.0
        && tolerance.is_finite()
        && tolerance > 0.0
}

#[cfg(test)]
#[path = "spatial_overlap_certificate/tests.rs"]
mod tests;
