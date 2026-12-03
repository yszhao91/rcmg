//! NURBS p-curve 与解析椭圆边界之间的有界重合证书。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_topo::ParametricCurve2D;

use super::curve_overlap::ParameterCurveOverlap;
use super::polynomial_bezier_spans::decompose_polynomial_nurbs;

const MAX_CERTIFICATE_DEPTH: usize = 24;

pub(super) enum BoundedParameterOverlap {
    Certified(ParameterCurveOverlap),
    Rejected,
    Unsupported,
}

pub(super) fn certify_nurbs_ellipse_overlap(
    first: &ParametricCurve2D,
    first_range: (f32, f32),
    second: &ParametricCurve2D,
    second_range: (f32, f32),
    tolerance: f32,
) -> BoundedParameterOverlap {
    match (first, second) {
        (
            ParametricCurve2D::Nurbs {
                degree,
                control_points,
                weights,
                knots,
            },
            ParametricCurve2D::EllipseArc {
                center,
                axis_u,
                axis_v,
            },
        ) => certify_ordered(
            Nurbs2 {
                degree: *degree,
                controls: control_points,
                weights,
                knots,
            },
            first,
            first_range,
            Ellipse2 {
                center: point64(*center),
                axis_u: point64(*axis_u),
                axis_v: point64(*axis_v),
            },
            second_range,
            tolerance,
        ),
        (ParametricCurve2D::EllipseArc { .. }, ParametricCurve2D::Nurbs { .. }) => {
            match certify_nurbs_ellipse_overlap(
                second,
                second_range,
                first,
                first_range,
                tolerance,
            ) {
                BoundedParameterOverlap::Certified(overlap) => {
                    BoundedParameterOverlap::Certified(ParameterCurveOverlap {
                        first: overlap.second,
                        second: overlap.first,
                        reversed: overlap.reversed,
                    })
                }
                outcome => outcome,
            }
        }
        _ => BoundedParameterOverlap::Unsupported,
    }
}

struct Nurbs2<'a> {
    degree: usize,
    controls: &'a [[f32; 2]],
    weights: &'a [f32],
    knots: &'a [f32],
}

#[derive(Clone, Copy)]
struct Ellipse2 {
    center: [f64; 2],
    axis_u: [f64; 2],
    axis_v: [f64; 2],
}

#[derive(Clone, Copy)]
struct CertifiedPiece {
    source: (f32, f32),
    angle: (f64, f64),
}

fn certify_ordered(
    nurbs: Nurbs2<'_>,
    source_curve: &ParametricCurve2D,
    source_range: (f32, f32),
    ellipse: Ellipse2,
    boundary_range: (f32, f32),
    tolerance: f32,
) -> BoundedParameterOverlap {
    if !tolerance.is_finite() || tolerance <= 0.0 || source_range.0 == source_range.1 {
        return BoundedParameterOverlap::Rejected;
    }
    let Some(mut spans) = decompose_polynomial_nurbs(
        nurbs.degree,
        nurbs.controls,
        nurbs.weights,
        nurbs.knots,
    ) else {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            let weight_range = nurbs.weights.iter().fold(
                (f32::INFINITY, f32::NEG_INFINITY),
                |(minimum, maximum), weight| (minimum.min(*weight), maximum.max(*weight)),
            );
            eprintln!(
                "RCMG parameter overlap unsupported decomposition: degree={}, controls={}, weights={:?}, knots={}, source={:?}",
                nurbs.degree,
                nurbs.controls.len(),
                weight_range,
                nurbs.knots.len(),
                source_range,
            );
        }
        return BoundedParameterOverlap::Unsupported;
    };
    let minimum = source_range.0.min(source_range.1);
    let maximum = source_range.0.max(source_range.1);
    spans.retain(|span| span.end > minimum && span.start < maximum);
    if source_range.1 < source_range.0 {
        spans.reverse();
    }
    let mut pieces = Vec::with_capacity(spans.len());
    let mut previous_angle = None;
    let mut direction = 0.0_f64;
    for span in spans {
        let low = span.start.max(minimum);
        let high = span.end.min(maximum);
        if high <= low {
            continue;
        }
        let source = if source_range.1 > source_range.0 {
            (low, high)
        } else {
            (high, low)
        };
        let local = (
            (source.0 - span.start) / (span.end - span.start),
            (source.1 - span.start) / (span.end - span.start),
        );
        let Some(controls) = restrict_bezier(&span.controls, local.0, local.1) else {
            #[cfg(feature = "std")]
            if crate::exact_boolean_trace::enabled() {
                eprintln!(
                    "RCMG parameter overlap unsupported restriction: span=({:?}, {:?}), source={source:?}, local={local:?}",
                    span.start,
                    span.end,
                );
            }
            return BoundedParameterOverlap::Unsupported;
        };
        let Some(raw_start) = ellipse_parameter(ellipse, controls[0]) else {
            return BoundedParameterOverlap::Rejected;
        };
        let start_angle = previous_angle
            .map(|previous| lift_near(raw_start, previous))
            .unwrap_or(raw_start);
        let Some(raw_end) = ellipse_parameter(ellipse, controls[controls.len() - 1]) else {
            return BoundedParameterOverlap::Rejected;
        };
        let mut end_angle = lift_near(raw_end, start_angle);
        if (end_angle - start_angle).abs() <= f64::EPSILON {
            let midpoint = controls[controls.len() / 2];
            let Some(raw_middle) = ellipse_parameter(ellipse, midpoint) else {
                return BoundedParameterOverlap::Rejected;
            };
            let middle = lift_near(raw_middle, start_angle);
            end_angle += if middle >= start_angle {
                core::f64::consts::TAU
            } else {
                -core::f64::consts::TAU
            };
        }
        let delta = end_angle - start_angle;
        if delta.abs() > core::f64::consts::PI || (direction != 0.0 && delta * direction <= 0.0)
        {
            return BoundedParameterOverlap::Rejected;
        }
        if !certify_bezier_ellipse_segment(
            &controls,
            ellipse,
            (start_angle, end_angle),
            tolerance as f64,
            0,
        ) {
            return BoundedParameterOverlap::Rejected;
        }
        direction = if direction == 0.0 { delta } else { direction };
        previous_angle = Some(end_angle);
        pieces.push(CertifiedPiece {
            source,
            angle: (start_angle, end_angle),
        });
    }
    let (Some(first), Some(last)) = (pieces.first(), pieces.last()) else {
        return BoundedParameterOverlap::Rejected;
    };
    let source_angles = (first.angle.0, last.angle.1);
    let Some((directed_overlap, shift)) = angular_intersection(source_angles, boundary_range) else {
        return BoundedParameterOverlap::Rejected;
    };
    let Some(source_start) = source_parameter_at_angle(
        source_curve,
        &pieces,
        ellipse,
        directed_overlap.0,
    ) else {
        return BoundedParameterOverlap::Rejected;
    };
    let Some(source_end) = source_parameter_at_angle(
        source_curve,
        &pieces,
        ellipse,
        directed_overlap.1,
    ) else {
        return BoundedParameterOverlap::Rejected;
    };
    let boundary = (
        (directed_overlap.0 - shift) as f32,
        (directed_overlap.1 - shift) as f32,
    );
    if source_start.to_bits() == source_end.to_bits()
        || boundary.0.to_bits() == boundary.1.to_bits()
    {
        return BoundedParameterOverlap::Rejected;
    }
    BoundedParameterOverlap::Certified(ParameterCurveOverlap {
        first: (source_start, source_end),
        second: boundary,
        reversed: (source_end - source_start).is_sign_negative()
            != (boundary.1 - boundary.0).is_sign_negative(),
    })
}

fn angular_intersection(
    source: (f64, f64),
    boundary: (f32, f32),
) -> Option<((f64, f64), f64)> {
    let source_low = source.0.min(source.1);
    let source_high = source.0.max(source.1);
    let boundary_middle = (boundary.0 as f64 + boundary.1 as f64) * 0.5;
    let source_middle = (source.0 + source.1) * 0.5;
    let center_shift = ((source_middle - boundary_middle) / core::f64::consts::TAU).round();
    let mut best = None;
    for offset in -2..=2 {
        let shift = (center_shift + offset as f64) * core::f64::consts::TAU;
        let first = boundary.0 as f64 + shift;
        let second = boundary.1 as f64 + shift;
        let low = source_low.max(first.min(second));
        let high = source_high.min(first.max(second));
        if high <= low {
            continue;
        }
        let directed = if source.1 > source.0 {
            (low, high)
        } else {
            (high, low)
        };
        let length = high - low;
        if best
            .as_ref()
            .is_none_or(|(_, _, best_length)| length > *best_length)
        {
            best = Some((directed, shift, length));
        }
    }
    best.map(|(range, shift, _)| (range, shift))
}

fn source_parameter_at_angle(
    curve: &ParametricCurve2D,
    pieces: &[CertifiedPiece],
    ellipse: Ellipse2,
    target: f64,
) -> Option<f32> {
    let piece = pieces.iter().find(|piece| {
        target >= piece.angle.0.min(piece.angle.1) - f64::EPSILON
            && target <= piece.angle.0.max(piece.angle.1) + f64::EPSILON
    })?;
    if (target - piece.angle.0).abs() <= f64::EPSILON {
        return Some(piece.source.0);
    }
    if (target - piece.angle.1).abs() <= f64::EPSILON {
        return Some(piece.source.1);
    }
    let increasing = piece.angle.1 > piece.angle.0;
    let mut start = piece.source.0;
    let mut end = piece.source.1;
    for _ in 0..48 {
        let middle = (start + end) * 0.5;
        if middle == start || middle == end {
            break;
        }
        let point = curve.evaluate(middle).ok()?;
        let angle = lift_near(ellipse_parameter(ellipse, point64(point))?, target);
        if (angle < target) == increasing {
            start = middle;
        } else {
            end = middle;
        }
    }
    Some((start + end) * 0.5)
}

fn certify_bezier_ellipse_segment(
    controls: &[[f64; 2]],
    ellipse: Ellipse2,
    angles: (f64, f64),
    tolerance: f64,
    depth: usize,
) -> bool {
    let ellipse_start = ellipse_point(ellipse, angles.0);
    let ellipse_end = ellipse_point(ellipse, angles.1);
    let endpoint_residual = distance(controls[0], ellipse_start).max(distance(
        controls[controls.len() - 1],
        ellipse_end,
    ));
    let scale = controls
        .iter()
        .flatten()
        .map(|value| value.abs())
        .fold(1.0_f64, f64::max);
    let admissible = tolerance + scale * f32::EPSILON as f64 * 4.0;
    if !endpoint_residual.is_finite() || endpoint_residual > admissible {
        return false;
    }
    let bound = if controls.len() == 4 {
        cubic_ellipse_deviation_bound(controls, ellipse, angles)
    } else {
        endpoint_residual
            + bezier_chord_deviation(controls)
            + ellipse_chord_deviation(ellipse, angles.1 - angles.0)
    };
    if bound <= admissible {
        return true;
    }
    if depth >= MAX_CERTIFICATE_DEPTH {
        return false;
    }
    let (left, right) = split_bezier(controls, 0.5);
    let Some(raw_middle) = ellipse_parameter(ellipse, left[left.len() - 1]) else {
        return false;
    };
    let middle = lift_near(raw_middle, (angles.0 + angles.1) * 0.5);
    if middle <= angles.0.min(angles.1) || middle >= angles.0.max(angles.1) {
        return false;
    }
    certify_bezier_ellipse_segment(&left, ellipse, (angles.0, middle), tolerance, depth + 1)
        && certify_bezier_ellipse_segment(
            &right,
            ellipse,
            (middle, angles.1),
            tolerance,
            depth + 1,
        )
}

/// 以端点一阶 Hermite 三次曲线为公共参考，控制网差给出多项式部分的
/// 凸包上界，椭圆四阶导余项给出解析部分的全区间上界。
fn cubic_ellipse_deviation_bound(
    controls: &[[f64; 2]],
    ellipse: Ellipse2,
    angles: (f64, f64),
) -> f64 {
    let delta = angles.1 - angles.0;
    let start = ellipse_point(ellipse, angles.0);
    let end = ellipse_point(ellipse, angles.1);
    let start_derivative = ellipse_derivative(ellipse, angles.0);
    let end_derivative = ellipse_derivative(ellipse, angles.1);
    let reference = [
        start,
        add(start, scale(start_derivative, delta / 3.0)),
        add(end, scale(end_derivative, -delta / 3.0)),
        end,
    ];
    let control_difference = controls
        .iter()
        .zip(reference)
        .map(|(source, target)| distance(*source, target))
        .fold(0.0, f64::max);
    let derivative_bound = length(ellipse.axis_u) + length(ellipse.axis_v);
    control_difference + derivative_bound * delta.abs().powi(4) / 384.0
}

fn ellipse_derivative(ellipse: Ellipse2, angle: f64) -> [f64; 2] {
    [
        -ellipse.axis_u[0] * angle.sin() + ellipse.axis_v[0] * angle.cos(),
        -ellipse.axis_u[1] * angle.sin() + ellipse.axis_v[1] * angle.cos(),
    ]
}

fn ellipse_parameter(ellipse: Ellipse2, point: [f64; 2]) -> Option<f64> {
    let determinant = ellipse.axis_u[0] * ellipse.axis_v[1]
        - ellipse.axis_u[1] * ellipse.axis_v[0];
    if !determinant.is_finite() || determinant.abs() <= f64::EPSILON {
        return None;
    }
    let delta = [point[0] - ellipse.center[0], point[1] - ellipse.center[1]];
    let cosine = (delta[0] * ellipse.axis_v[1] - delta[1] * ellipse.axis_v[0]) / determinant;
    let sine = (ellipse.axis_u[0] * delta[1] - ellipse.axis_u[1] * delta[0]) / determinant;
    Some(sine.atan2(cosine))
}

fn ellipse_point(ellipse: Ellipse2, angle: f64) -> [f64; 2] {
    [
        ellipse.center[0] + ellipse.axis_u[0] * angle.cos() + ellipse.axis_v[0] * angle.sin(),
        ellipse.center[1] + ellipse.axis_u[1] * angle.cos() + ellipse.axis_v[1] * angle.sin(),
    ]
}

fn ellipse_chord_deviation(ellipse: Ellipse2, sweep: f64) -> f64 {
    let axis_bound = length(ellipse.axis_u).max(length(ellipse.axis_v));
    axis_bound * sweep.abs() * sweep.abs() * 0.125
}

fn lift_near(angle: f64, reference: f64) -> f64 {
    angle + ((reference - angle) / core::f64::consts::TAU).round() * core::f64::consts::TAU
}

fn restrict_bezier(
    controls: &[[f64; 2]],
    start: f32,
    end: f32,
) -> Option<Vec<[f64; 2]>> {
    if controls.len() < 2 || !(0.0..=1.0).contains(&start) || !(0.0..=1.0).contains(&end) {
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

fn split_bezier(controls: &[[f64; 2]], parameter: f64) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    let mut work = controls.to_vec();
    let mut left = Vec::with_capacity(controls.len());
    let mut right = Vec::with_capacity(controls.len());
    left.push(work[0]);
    right.push(work[work.len() - 1]);
    for count in (1..controls.len()).rev() {
        for index in 0..count {
            work[index] = lerp(work[index], work[index + 1], parameter);
        }
        left.push(work[0]);
        right.push(work[count - 1]);
    }
    right.reverse();
    (left, right)
}

fn bezier_chord_deviation(controls: &[[f64; 2]]) -> f64 {
    let degree = (controls.len() - 1) as f64;
    controls
        .iter()
        .enumerate()
        .map(|(index, control)| {
            distance(
                *control,
                lerp(controls[0], controls[controls.len() - 1], index as f64 / degree),
            )
        })
        .fold(0.0, f64::max)
}

fn point64(point: [f32; 2]) -> [f64; 2] {
    [point[0] as f64, point[1] as f64]
}

fn lerp(first: [f64; 2], second: [f64; 2], parameter: f64) -> [f64; 2] {
    [
        first[0] * (1.0 - parameter) + second[0] * parameter,
        first[1] * (1.0 - parameter) + second[1] * parameter,
    ]
}

fn add(first: [f64; 2], second: [f64; 2]) -> [f64; 2] {
    [first[0] + second[0], first[1] + second[1]]
}

fn scale(value: [f64; 2], factor: f64) -> [f64; 2] {
    [value[0] * factor, value[1] * factor]
}

fn distance(first: [f64; 2], second: [f64; 2]) -> f64 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}

fn length(value: [f64; 2]) -> f64 {
    value[0].hypot(value[1])
}

#[cfg(test)]
#[path = "parameter_overlap_certificate/tests.rs"]
mod tests;
