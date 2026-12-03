//! NURBS 齐次导曲线与有理商法则。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use super::NurbsCurve;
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
    let homogeneous = homogeneous_derivatives(curve, parameter, order.min(curve.degree()));
    let denominator = homogeneous[0].weight;
    // 有理商的高阶导数不受齐次多项式次数限制；只保最近p+1阶，空间不随order增长。
    let slots = homogeneous.len();
    let mut rational = alloc::vec![XYZ::ZERO; slots];
    rational[0] = homogeneous[0].numerator / denominator;
    for derivative_order in 1..=order {
        let mut numerator = homogeneous
            .get(derivative_order)
            .map_or(XYZ::ZERO, |v| v.numerator);
        for weight_order in 1..=derivative_order.min(curve.degree()) {
            let coefficient = binomial::<T>(derivative_order, weight_order);
            numerator = numerator
                - rational[(derivative_order - weight_order) % slots]
                    * (coefficient * homogeneous[weight_order].weight);
        }
        rational[derivative_order % slots] = numerator / denominator;
    }
    rational[order % slots]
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
    curve: &NurbsCurve<T>,
    parameter: T,
    order: usize,
) -> Vec<HomogeneousPoint<T>> {
    // 非零基仅涉及当前span的p+1点；远端权重不得改变本地齐次尺度。
    let degree = curve.degree();
    let span = knot_span(
        curve.control_points().len(),
        degree,
        curve.knots(),
        parameter,
    );
    let first = span - degree;
    let weights = &curve.weights()[first..=span];
    let knots = &curve.knots()[first..=span + degree + 1];
    let scale = weights.iter().fold(T::zero(), |m, &w| m.max(w.abs()));
    let controls = curve.control_points()[first..=span]
        .iter()
        .copied()
        .zip(weights.iter().copied())
        .map(|(point, weight)| HomogeneousPoint {
            numerator: point * (weight / scale),
            weight: weight / scale,
        })
        .collect::<Vec<_>>();
    derivatives(controls, knots, degree, parameter, order)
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
    derivatives(controls, knots, degree, parameter, order)[order].numerator
}

fn derivatives<T: FloatScalar>(
    mut controls: Vec<HomogeneousPoint<T>>,
    mut knots: &[T],
    mut degree: usize,
    parameter: T,
    order: usize,
) -> Vec<HomogeneousPoint<T>> {
    let mut derivatives = Vec::with_capacity(order + 1);
    for derivative_order in 0..=order {
        derivatives.push(evaluate_bspline(&controls, knots, degree, parameter));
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
    let factor = T::from_f32(degree as f32);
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
    basis.into_iter().enumerate().fold(
        HomogeneousPoint {
            numerator: XYZ::ZERO,
            weight: T::zero(),
        },
        |sum, (local, value)| HomogeneousPoint {
            numerator: sum.numerator + controls[first + local].numerator * value,
            weight: sum.weight + controls[first + local].weight * value,
        },
    )
}

fn binomial<T: FloatScalar>(n: usize, k: usize) -> T {
    let reduced = k.min(n - k);
    let mut value = T::one();
    for index in 1..=reduced {
        value = value * T::from_f32((n - (index - 1)) as f32) / T::from_f32(index as f32);
    }
    value
}
