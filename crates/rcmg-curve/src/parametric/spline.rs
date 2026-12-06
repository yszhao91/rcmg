//! Bezier、B-Spline/NURBS 与有理二次曲线算法。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::ParametricCurve;
use crate::CurveJet;

pub(super) fn bezier_jet(points: &[XYZ<f32>], t: f32) -> CurveJet {
    let first = derivative_polygon(points);
    let second = derivative_polygon(&first);
    CurveJet {
        point: de_casteljau(points, t),
        first: de_casteljau(&first, t),
        second: if second.is_empty() {
            XYZ::new(0.0, 0.0, 0.0)
        } else {
            de_casteljau(&second, t)
        },
    }
}

pub(super) fn de_casteljau(points: &[XYZ<f32>], t: f32) -> XYZ<f32> {
    let mut work = points.to_vec();
    for level in 1..work.len() {
        for index in 0..work.len() - level {
            work[index] = work[index] * (1.0 - t) + work[index + 1] * t;
        }
    }
    work[0]
}

pub(super) fn rational_bspline(
    degree: usize,
    points: &[XYZ<f32>],
    knots: &[f32],
    weights: &[f32],
    t: f32,
) -> XYZ<f32> {
    if points.is_empty() || degree >= points.len() || knots.len() < points.len() + degree + 1 {
        return points.first().copied().unwrap_or(XYZ::new(0.0, 0.0, 0.0));
    }
    let span = knot_span(degree, points.len(), knots, t);
    let basis = local_basis(span, degree, knots, t);
    let first = span - degree;
    let mut numerator = XYZ::new(0.0, 0.0, 0.0);
    let mut denominator = 0.0;
    for (local, value) in basis.into_iter().enumerate() {
        let index = first + local;
        let weighted = value * weights.get(index).copied().unwrap_or(1.0);
        numerator += points[index] * weighted;
        denominator += weighted;
    }
    if denominator.abs() <= 1.0e-8 {
        points[first]
    } else {
        numerator / denominator
    }
}

pub(super) fn rational_quadratic(
    start: XYZ<f32>,
    control: XYZ<f32>,
    end: XYZ<f32>,
    weight: f32,
    t: f32,
) -> XYZ<f32> {
    let inverse = 1.0 - t;
    let a = inverse * inverse;
    let b = 2.0 * weight * inverse * t;
    let c = t * t;
    (start * a + control * b + end * c) / (a + b + c).max(1.0e-8)
}

pub(super) fn numerical_jet(curve: &ParametricCurve, t: f32) -> CurveJet {
    let (start, end) = curve.domain();
    let h = ((end - start).abs() * 1.0e-4).max(1.0e-5);
    let point = curve.point_at(t);
    let before = curve.point_at(t - h);
    let after = curve.point_at(t + h);
    CurveJet {
        point,
        first: (after - before) / (2.0 * h),
        second: (after - point * 2.0 + before) / (h * h),
    }
}

fn derivative_polygon(points: &[XYZ<f32>]) -> Vec<XYZ<f32>> {
    let degree = points.len().saturating_sub(1) as f32;
    points
        .windows(2)
        .map(|pair| (pair[1] - pair[0]) * degree)
        .collect()
}

fn knot_span(degree: usize, count: usize, knots: &[f32], parameter: f32) -> usize {
    crate::spline_basis::knot_span(count, degree, knots, parameter)
}

fn local_basis(span: usize, degree: usize, knots: &[f32], parameter: f32) -> Vec<f32> {
    // 原CAD分母门槛与先除后乘算序保留为策略；遍历只走原Curve一份。
    crate::spline_basis::basis_accumulation(degree, 0.0, 1.0, |column, row, previous| {
        let left = parameter - knots[span + 1 - column + row];
        let right = knots[span + row + 1] - parameter;
        let denominator = right + left;
        let temporary = if denominator.abs() <= 1.0e-8 {
            0.0
        } else {
            previous / denominator
        };
        (right * temporary, left * temporary)
    })
}
