//! Bezier、B-Spline/NURBS 与有理二次曲线算法。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use super::ParametricCurve;
use crate::CurveJet;

pub(super) fn bezier_jet<T: FloatScalar>(points: &[XYZ<T>], t: T) -> CurveJet<T> {
    let first = derivative_polygon(points);
    let second = derivative_polygon(&first);
    CurveJet {
        point: de_casteljau(points, t),
        first: de_casteljau(&first, t),
        second: if second.is_empty() {
            XYZ::new(T::ZERO, T::ZERO, T::ZERO)
        } else {
            de_casteljau(&second, t)
        },
    }
}

pub(super) fn de_casteljau<T: FloatScalar>(points: &[XYZ<T>], t: T) -> XYZ<T> {
    let mut work = points.to_vec();
    for level in 1..work.len() {
        for index in 0..work.len() - level {
            work[index] = work[index] * (T::ONE - t) + work[index + 1] * t;
        }
    }
    work[0]
}

pub(super) fn rational_bspline<T: FloatScalar>(
    degree: usize,
    points: &[XYZ<T>],
    knots: &[T],
    weights: &[T],
    t: T,
) -> XYZ<T> {
    if points.is_empty() || degree >= points.len() || knots.len() < points.len() + degree + 1 {
        return points
            .first()
            .copied()
            .unwrap_or(XYZ::new(T::ZERO, T::ZERO, T::ZERO));
    }
    if T::MANTISSA_DIGITS > f32::MANTISSA_DIGITS {
        return crate::nurbs::evaluate_rational(points, weights, knots, degree, t);
    }
    let span = knot_span(degree, points.len(), knots, t);
    let basis = local_basis(span, degree, knots, t);
    let first = span - degree;
    let mut numerator = XYZ::new(T::ZERO, T::ZERO, T::ZERO);
    let mut denominator = T::ZERO;
    for (local, value) in basis.into_iter().enumerate() {
        let index = first + local;
        let weighted = value * weights.get(index).copied().unwrap_or(T::ONE);
        numerator += points[index] * weighted;
        denominator = denominator + weighted;
    }
    if denominator.abs() <= T::from_f64(1.0e-8) {
        points[first]
    } else {
        numerator / denominator
    }
}

pub(super) fn rational_quadratic<T: FloatScalar>(
    start: XYZ<T>,
    control: XYZ<T>,
    end: XYZ<T>,
    weight: T,
    t: T,
) -> XYZ<T> {
    if T::MANTISSA_DIGITS > f32::MANTISSA_DIGITS {
        return crate::nurbs::evaluate_rational(
            &[start, control, end],
            &[T::ONE, weight, T::ONE],
            &[T::ZERO, T::ZERO, T::ZERO, T::ONE, T::ONE, T::ONE],
            2,
            t,
        );
    }
    let inverse = T::ONE - t;
    let a = inverse * inverse;
    let b = T::from_f64(2.0) * weight * inverse * t;
    let c = t * t;
    (start * a + control * b + end * c) / super::numeric::denominator(a + b + c, 1.0e-8)
}

/// 原生高精度有理曲线复用NURBS的齐次导数与商递推，不差分、不复制整条曲线。
pub(super) fn native_rational_jet<T: FloatScalar>(curve: &ParametricCurve<T>, t: T) -> CurveJet<T> {
    match curve {
        ParametricCurve::BSpline {
            degree,
            control_points,
            knots,
            weights,
            ..
        } => crate::nurbs::rational_jet(control_points, weights, knots, *degree, t),
        ParametricCurve::RationalQuadratic {
            start,
            control,
            end,
            weight,
        } => crate::nurbs::rational_jet(
            &[*start, *control, *end],
            &[T::ONE, *weight, T::ONE],
            &[T::ZERO, T::ZERO, T::ZERO, T::ONE, T::ONE, T::ONE],
            2,
            t,
        ),
        _ => unreachable!("仅有理曲线进入齐次求导内核"),
    }
}

pub(super) fn numerical_jet<T: FloatScalar>(curve: &ParametricCurve<T>, t: T) -> CurveJet<T> {
    let (start, end) = curve.domain();
    let h = ((end - start).abs() * T::from_f64(1.0e-4)).max(T::from_f64(1.0e-5));
    let point = curve.point_at(t);
    let before = curve.point_at(t - h);
    let after = curve.point_at(t + h);
    CurveJet {
        point,
        first: (after - before) / (T::from_f64(2.0) * h),
        second: (after - point * T::from_f64(2.0) + before) / (h * h),
    }
}

fn derivative_polygon<T: FloatScalar>(points: &[XYZ<T>]) -> Vec<XYZ<T>> {
    let degree = T::from_f64(points.len().saturating_sub(1) as f64);
    points
        .windows(2)
        .map(|pair| (pair[1] - pair[0]) * degree)
        .collect()
}

fn knot_span<T: FloatScalar>(degree: usize, count: usize, knots: &[T], parameter: T) -> usize {
    crate::spline_basis::knot_span(count, degree, knots, parameter)
}

fn local_basis<T: FloatScalar>(span: usize, degree: usize, knots: &[T], parameter: T) -> Vec<T> {
    // 原CAD分母门槛与先除后乘算序保留为策略；遍历只走原Curve一份。
    crate::spline_basis::basis_accumulation(degree, T::ZERO, T::ONE, |column, row, previous| {
        let left = parameter - knots[span + 1 - column + row];
        let right = knots[span + row + 1] - parameter;
        let denominator = right + left;
        let temporary = if denominator.abs() <= T::from_f64(1.0e-8) {
            T::ZERO
        } else {
            previous / denominator
        };
        (right * temporary, left * temporary)
    })
}
