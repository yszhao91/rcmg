//! Bezier、B-Spline/NURBS 与有理二次曲线算法。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;

use super::ParametricCurve;
use crate::CurveJet;

pub(super) fn bezier_jet<T: DifferentiableScalar>(points: &[XYZ<T>], t: T) -> CurveJet<T> {
    let first = derivative_polygon(points);
    let second = derivative_polygon(&first);
    CurveJet {
        point: de_casteljau(points, t.clone()),
        first: de_casteljau(&first, t.clone()),
        second: if second.is_empty() {
            XYZ::new(T::constant(0.0), T::constant(0.0), T::constant(0.0))
        } else {
            de_casteljau(&second, t)
        },
    }
}

pub(super) fn de_casteljau<T: DifferentiableScalar>(points: &[XYZ<T>], t: T) -> XYZ<T> {
    let mut work = points.to_vec();
    for level in 1..work.len() {
        for index in 0..work.len() - level {
            work[index] = work[index].clone() * (T::constant(1.0) - t.clone())
                + work[index + 1].clone() * t.clone();
        }
    }
    work[0].clone()
}

pub(super) fn rational_quadratic<T: DifferentiableScalar>(
    start: XYZ<T>,
    control: XYZ<T>,
    end: XYZ<T>,
    weight: T,
    t: T,
) -> XYZ<T> {
    crate::nurbs::evaluate_rational(
        &[start, control, end],
        &[T::constant(1.0), weight, T::constant(1.0)],
        &[
            T::constant(0.0),
            T::constant(0.0),
            T::constant(0.0),
            T::constant(1.0),
            T::constant(1.0),
            T::constant(1.0),
        ],
        2,
        t,
    )
}

/// f32/f64与AD共用NURBS齐次导数及商递推；不以夹域后的中心差分冒充端点导数。
pub(super) fn native_rational_jet<T: DifferentiableScalar>(
    curve: &ParametricCurve<T>,
    t: T,
) -> CurveJet<T> {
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
            &[start.clone(), control.clone(), end.clone()],
            &[T::constant(1.0), weight.clone(), T::constant(1.0)],
            &[
                T::constant(0.0),
                T::constant(0.0),
                T::constant(0.0),
                T::constant(1.0),
                T::constant(1.0),
                T::constant(1.0),
            ],
            2,
            t,
        ),
        _ => unreachable!("仅有理曲线进入齐次求导内核"),
    }
}

fn derivative_polygon<T: DifferentiableScalar>(points: &[XYZ<T>]) -> Vec<XYZ<T>> {
    let degree = T::constant(points.len().saturating_sub(1) as f64);
    points
        .windows(2)
        .map(|pair| (pair[1].clone() - pair[0].clone()) * degree.clone())
        .collect()
}
