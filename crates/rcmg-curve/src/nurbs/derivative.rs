//! NURBS 齐次导曲线与有理商法则。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use super::NurbsCurve;
mod quotient;
use crate::spline_basis::{knot_span, local_basis};

#[derive(Clone, Copy)]
struct HomogeneousPoint<T: FloatScalar> {
    numerator: XYZ<T>,
    weight: T,
}

pub(super) fn evaluate<T: FloatScalar>(
    curve: &NurbsCurve<T>,
    parameter: T,
    order: usize,
) -> XYZ<T> {
    let (origin, homogeneous) = homogeneous_derivatives(
        curve.control_points(),
        curve.weights(),
        curve.knots(),
        curve.degree(),
        parameter,
        order.min(curve.degree()),
    );
    let derivative = quotient::derivative(&homogeneous, order);
    if order == 0 && T::MANTISSA_DIGITS > f32::MANTISSA_DIGITS {
        derivative + origin
    } else {
        derivative
    }
}

/// 同一次齐次导数计算产生原生位置、一阶及二阶Jet。
pub(crate) fn jet_parts<T: FloatScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    parameter: T,
) -> crate::CurveJet<T> {
    let (origin, homogeneous) =
        homogeneous_derivatives(points, weights, knots, degree, parameter, degree.min(2));
    let mut jet = quotient::jet(&homogeneous);
    if T::MANTISSA_DIGITS > f32::MANTISSA_DIGITS {
        jet.point = jet.point + origin;
    }
    jet
}

pub(super) fn regular_tangent<T: FloatScalar>(curve: &NurbsCurve<T>, parameter: T) -> XYZ<T> {
    let first = evaluate(curve, parameter, 1);
    let threshold = T::from_f32(1.0e-10);
    if first.length() > threshold {
        return first;
    }
    let (start, end) = curve.parameter_range();
    if parameter > start && parameter < end {
        return first;
    }
    for order in 2..=curve.degree() {
        let mut candidate = evaluate(curve, parameter, order);
        if candidate.length() <= threshold {
            continue;
        }
        if parameter >= end && order % 2 == 0 {
            candidate = candidate * T::from_f32(-1.0);
        }
        return candidate;
    }
    XYZ::ZERO
}

fn homogeneous_derivatives<T: FloatScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    parameter: T,
    order: usize,
) -> (XYZ<T>, Vec<HomogeneousPoint<T>>) {
    // 非零基仅涉及当前span的p+1点；远端权重不得改变本地齐次尺度。
    let span = knot_span(points.len(), degree, knots, parameter);
    let first = span - degree;
    let high_precision = T::MANTISSA_DIGITS > f32::MANTISSA_DIGITS;
    let basis = local_basis(span, degree, knots, parameter);
    let weights = &weights[first..=span];
    let knots = &knots[first..=span + degree + 1];
    let scale = weights.iter().fold(T::zero(), |m, &w| m.max(w.abs()));
    let origin = super::evaluation::active_origin(&points[first..=span], weights, &basis, scale);
    let controls = points[first..=span]
        .iter()
        .copied()
        .zip(weights.iter().copied())
        .map(|(point, weight)| HomogeneousPoint {
            numerator: (if high_precision {
                point - origin
            } else {
                point
            }) * (weight / scale),
            weight: weight / scale,
        })
        .collect::<Vec<_>>();
    (
        origin,
        derivatives(controls, knots, degree, parameter, order, Some(&basis)),
    )
}

/// 普通B样条是单位权重特例，复用同一导数控制点与节点裁剪。
pub(crate) fn polynomial<T: FloatScalar>(
    points: &[XYZ<T>],
    knots: &[T],
    degree: usize,
    parameter: T,
    order: usize,
) -> XYZ<T> {
    let controls = points
        .iter()
        .map(|&point| HomogeneousPoint {
            numerator: point,
            weight: T::one(),
        })
        .collect();
    derivatives(controls, knots, degree, parameter, order, None)[order].numerator
}

fn derivatives<T: FloatScalar>(
    mut controls: Vec<HomogeneousPoint<T>>,
    mut knots: &[T],
    mut degree: usize,
    parameter: T,
    order: usize,
    first_basis: Option<&[T]>,
) -> Vec<HomogeneousPoint<T>> {
    let mut derivatives = Vec::with_capacity(order + 1);
    for derivative_order in 0..=order {
        derivatives.push(if derivative_order == 0 {
            first_basis.map_or_else(
                || evaluate_bspline(&controls, knots, degree, parameter),
                |basis| accumulate(&controls, basis),
            )
        } else {
            evaluate_bspline(&controls, knots, degree, parameter)
        });
        if derivative_order == order {
            break;
        }
        controls = derivative_controls(&controls, knots, degree);
        knots = &knots[1..knots.len() - 1];
        degree -= 1;
    }
    derivatives
}

fn derivative_controls<T: FloatScalar>(
    controls: &[HomogeneousPoint<T>],
    knots: &[T],
    degree: usize,
) -> Vec<HomogeneousPoint<T>> {
    let factor = T::from_f64(degree as f64);
    controls
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            let denominator = knots[index + degree + 1] - knots[index + 1];
            if denominator == T::zero() {
                return HomogeneousPoint {
                    numerator: XYZ::ZERO,
                    weight: T::zero(),
                };
            }
            HomogeneousPoint {
                numerator: ((pair[1].numerator - pair[0].numerator) / denominator) * factor,
                weight: ((pair[1].weight - pair[0].weight) / denominator) * factor,
            }
        })
        .collect()
}

fn evaluate_bspline<T: FloatScalar>(
    controls: &[HomogeneousPoint<T>],
    knots: &[T],
    degree: usize,
    parameter: T,
) -> HomogeneousPoint<T> {
    let span = knot_span(controls.len(), degree, knots, parameter);
    let basis = local_basis(span, degree, knots, parameter);
    let first = span - degree;
    accumulate(&controls[first..], &basis)
}

fn accumulate<T: FloatScalar>(
    controls: &[HomogeneousPoint<T>],
    basis: &[T],
) -> HomogeneousPoint<T> {
    basis.iter().copied().enumerate().fold(
        HomogeneousPoint {
            numerator: XYZ::ZERO,
            weight: T::zero(),
        },
        |sum, (local, value)| HomogeneousPoint {
            numerator: sum.numerator + controls[local].numerator * value,
            weight: sum.weight + controls[local].weight * value,
        },
    )
}
