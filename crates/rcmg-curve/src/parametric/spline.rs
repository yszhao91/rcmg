//! Bezier、B-Spline/NURBS 与有理二次曲线算法。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;

use super::ParametricCurve;
use crate::CurveJet;

pub(super) fn bezier_jet<T: DifferentiableScalar>(points: &[XYZ<T>], t: T) -> CurveJet<T> {
    // 常用线性/二次/三次曲线的导数多边形很小，直接借用栈数组。
    // 保持原差分及de Casteljau运算顺序；高阶与动态AD仍遵守原标量合同。
    if (2..=4).contains(&points.len()) {
        let degree = points.len() - 1;
        let first: [XYZ<T>; 3] = core::array::from_fn(|i| {
            if i < degree {
                (points[i + 1].clone() - points[i].clone()) * T::constant(degree as f64)
            } else {
                zero()
            }
        });
        let second: [XYZ<T>; 2] = core::array::from_fn(|i| {
            if i + 1 < degree {
                (first[i + 1].clone() - first[i].clone()) * T::constant((degree - 1) as f64)
            } else {
                zero()
            }
        });
        return jet_from_polygons(points, &first[..degree], &second[..degree - 1], t);
    }
    let first = derivative_polygon(points);
    let second = derivative_polygon(&first);
    jet_from_polygons(points, &first, &second, t)
}

fn zero<T: DifferentiableScalar>() -> XYZ<T> {
    XYZ::new(T::constant(0.0), T::constant(0.0), T::constant(0.0))
}

fn jet_from_polygons<T: DifferentiableScalar>(
    points: &[XYZ<T>],
    first: &[XYZ<T>],
    second: &[XYZ<T>],
    t: T,
) -> CurveJet<T> {
    CurveJet {
        point: de_casteljau(points, t.clone()),
        first: de_casteljau(first, t.clone()),
        second: if second.is_empty() {
            zero()
        } else {
            de_casteljau(second, t)
        },
    }
}

pub(super) fn de_casteljau<T: DifferentiableScalar>(points: &[XYZ<T>], t: T) -> XYZ<T> {
    // 同一归约正文：常用阶数避免每个采样点重新分配；高阶仍用原O(n)工作区。
    match points {
        [a] => a.clone(),
        [a, b] => reduce(&mut [a.clone(), b.clone()], t),
        [a, b, c] => reduce(&mut [a.clone(), b.clone(), c.clone()], t),
        [a, b, c, d] => reduce(&mut [a.clone(), b.clone(), c.clone(), d.clone()], t),
        _ => reduce(&mut points.to_vec(), t),
    }
}

fn reduce<T: DifferentiableScalar>(work: &mut [XYZ<T>], t: T) -> XYZ<T> {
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
