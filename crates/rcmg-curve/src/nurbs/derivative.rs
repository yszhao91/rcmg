//! NURBS 齐次导曲线与有理商法则。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_traits::DifferentiableScalar;

use super::NurbsCurve;
mod quotient;
use crate::spline_basis::{knot_span_by, local_basis};

#[derive(Clone, Copy)]
struct HomogeneousPoint<T> {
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
    if order == 0 {
        derivative + origin
    } else {
        derivative
    }
}

/// 同一次齐次导数计算产生原生位置、一阶及二阶Jet。
pub(crate) fn jet_parts<T: DifferentiableScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    parameter: T,
) -> crate::CurveJet<T> {
    let (origin, homogeneous) =
        homogeneous_derivatives(points, weights, knots, degree, parameter, degree.min(2));
    let mut jet = quotient::jet(&homogeneous);
    jet.point = jet.point + origin;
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

fn homogeneous_derivatives<T: DifferentiableScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    parameter: T,
    order: usize,
) -> (XYZ<T>, Vec<HomogeneousPoint<T>>) {
    // 非零基仅涉及当前span的p+1点；远端权重不得改变本地齐次尺度。
    let span = knot_span_by(
        points.len(),
        degree,
        |i| knots[i].value(),
        parameter.value(),
    );
    let first = span - degree;
    let basis = local_basis(span, degree, knots, parameter.clone());
    let weights = &weights[first..=span];
    let knots = &knots[first..=span + degree + 1];
    let scale = weights.iter().fold(T::constant(0.0), |m, w| {
        let absolute = w.clone().abs_value();
        if absolute.value() > m.value() {
            absolute
        } else {
            m
        }
    });
    let origin =
        super::evaluation::active_origin(&points[first..=span], weights, &basis, scale.clone());
    let controls = points[first..=span]
        .iter()
        .cloned()
        .zip(weights.iter().cloned())
        .map(|(point, weight)| HomogeneousPoint {
            numerator: (point - origin.clone()) * (weight.clone() / scale.clone()),
            weight: weight / scale.clone(),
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

fn derivatives<T: DifferentiableScalar>(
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
                || evaluate_bspline(&controls, knots, degree, parameter.clone()),
                |basis| accumulate(&controls, basis),
            )
        } else {
            evaluate_bspline(&controls, knots, degree, parameter.clone())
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

fn derivative_controls<T: DifferentiableScalar>(
    controls: &[HomogeneousPoint<T>],
    knots: &[T],
    degree: usize,
) -> Vec<HomogeneousPoint<T>> {
    let factor = T::constant(degree as f64);
    controls
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            let denominator = knots[index + degree + 1].clone() - knots[index + 1].clone();
            if denominator.value() == 0.0 {
                return HomogeneousPoint {
                    numerator: XYZ::new(T::constant(0.0), T::constant(0.0), T::constant(0.0)),
                    weight: T::constant(0.0),
                };
            }
            HomogeneousPoint {
                numerator: ((pair[1].numerator.clone() - pair[0].numerator.clone())
                    / denominator.clone())
                    * factor.clone(),
                weight: ((pair[1].weight.clone() - pair[0].weight.clone()) / denominator)
                    * factor.clone(),
            }
        })
        .collect()
}

fn evaluate_bspline<T: DifferentiableScalar>(
    controls: &[HomogeneousPoint<T>],
    knots: &[T],
    degree: usize,
    parameter: T,
) -> HomogeneousPoint<T> {
    let span = knot_span_by(
        controls.len(),
        degree,
        |i| knots[i].value(),
        parameter.value(),
    );
    let basis = local_basis(span, degree, knots, parameter);
    let first = span - degree;
    accumulate(&controls[first..], &basis)
}

fn accumulate<T: DifferentiableScalar>(
    controls: &[HomogeneousPoint<T>],
    basis: &[T],
) -> HomogeneousPoint<T> {
    basis.iter().cloned().enumerate().fold(
        HomogeneousPoint {
            numerator: XYZ::new(T::constant(0.0), T::constant(0.0), T::constant(0.0)),
            weight: T::constant(0.0),
        },
        |sum, (local, value)| HomogeneousPoint {
            numerator: sum.numerator + controls[local].numerator.clone() * value.clone(),
            weight: sum.weight + controls[local].weight.clone() * value,
        },
    )
}
