//! 圆/圆弧基向量与定向弧跨；保原端点及数值合同。
use crate::CurveJet;

use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;
pub(super) fn circular_axes<T: DifferentiableScalar>(
    center: XYZ<T>,
    rim: XYZ<T>,
    normal: XYZ<T>,
) -> (XYZ<T>, XYZ<T>) {
    let radial = rim - center;
    let unit_normal = normal.clone() / super::numeric::length(normal);
    let perpendicular = unit_normal.cross(radial.clone());
    (
        radial.clone(),
        perpendicular.clone() / super::numeric::length(perpendicular)
            * super::numeric::length(radial),
    )
}
pub(super) fn circular_point<T: DifferentiableScalar>(
    center: XYZ<T>,
    rim: XYZ<T>,
    normal: XYZ<T>,
    angle: T,
) -> XYZ<T> {
    let (u, v) = circular_axes(center.clone(), rim, normal);
    center + u * angle.clone().cos() + v * angle.sin()
}
pub(super) fn circular_jet<T: DifferentiableScalar>(
    center: XYZ<T>,
    rim: XYZ<T>,
    normal: XYZ<T>,
    angle: T,
    scale: T,
) -> CurveJet<T> {
    let (u, v) = circular_axes(center.clone(), rim, normal);
    CurveJet {
        point: center + u.clone() * angle.clone().cos() + v.clone() * angle.clone().sin(),
        first: (-u.clone() * angle.clone().sin() + v.clone() * angle.clone().cos()) * scale.clone(),
        second: (-u * angle.clone().cos() - v * angle.sin()) * scale.clone() * scale,
    }
}
pub(super) fn circular_arc_span<T: DifferentiableScalar>(
    center: XYZ<T>,
    start: XYZ<T>,
    end: XYZ<T>,
    normal: XYZ<T>,
    clockwise: bool,
) -> T {
    let (u, v) = circular_axes(center.clone(), start, normal);
    let relative = end - center;
    // 方向点积不形成半径平方；不能把任意m²下限当作合法小圆的尺度。
    let direction = relative.clone() / super::numeric::length(relative);
    let mut angle = direction
        .clone()
        .dot(v.clone() / super::numeric::length(v))
        .atan2(direction.dot(u.clone() / super::numeric::length(u)));
    if clockwise {
        if angle.value() > 0.0 {
            angle = angle - T::constant(core::f64::consts::TAU);
        }
    } else if angle.value() < 0.0 {
        angle = angle + T::constant(core::f64::consts::TAU);
    }
    angle
}
pub(super) fn directed_span<T: DifferentiableScalar>(start: T, end: T, clockwise: bool) -> T {
    if clockwise {
        -((start - end).rem_euclid(T::constant(core::f64::consts::TAU)))
    } else {
        (end - start).rem_euclid(T::constant(core::f64::consts::TAU))
    }
}
