//! 圆/圆弧基向量与定向弧跨；保原端点及数值合同。
use crate::CurveJet;

use rcmg_core::{FloatScalar, XYZ};
pub(super) fn circular_axes<T: FloatScalar>(
    center: XYZ<T>,
    rim: XYZ<T>,
    normal: XYZ<T>,
) -> (XYZ<T>, XYZ<T>) {
    let radial = rim - center;
    let unit_normal = normal / super::numeric::denominator(super::numeric::length(normal), 1.0e-8);
    let perpendicular = unit_normal.cross(radial);
    (
        radial,
        perpendicular / super::numeric::denominator(super::numeric::length(perpendicular), 1.0e-8)
            * super::numeric::length(radial),
    )
}
pub(super) fn circular_point<T: FloatScalar>(
    center: XYZ<T>,
    rim: XYZ<T>,
    normal: XYZ<T>,
    angle: T,
) -> XYZ<T> {
    let (u, v) = circular_axes(center, rim, normal);
    center + u * angle.cos() + v * angle.sin()
}
pub(super) fn circular_jet<T: FloatScalar>(
    center: XYZ<T>,
    rim: XYZ<T>,
    normal: XYZ<T>,
    angle: T,
    scale: T,
) -> CurveJet<T> {
    let (u, v) = circular_axes(center, rim, normal);
    CurveJet {
        point: center + u * angle.cos() + v * angle.sin(),
        first: (-u * angle.sin() + v * angle.cos()) * scale,
        second: (-u * angle.cos() - v * angle.sin()) * scale * scale,
    }
}
pub(super) fn circular_arc_span<T: FloatScalar>(
    center: XYZ<T>,
    start: XYZ<T>,
    end: XYZ<T>,
    normal: XYZ<T>,
    clockwise: bool,
) -> T {
    let (u, v) = circular_axes(center, start, normal);
    let relative = end - center;
    let mut angle = if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS {
        let radius_squared = u.dot(u).max(T::from_f64(1.0e-8));
        (relative.dot(v) / radius_squared).atan2(relative.dot(u) / radius_squared)
    } else {
        // 方向点积避免半径平方上下溢；不以米制固定阈值裁掉合法微小圆弧。
        let direction = relative / super::numeric::length(relative);
        direction
            .dot(v / super::numeric::length(v))
            .atan2(direction.dot(u / super::numeric::length(u)))
    };
    if clockwise {
        if angle > T::ZERO {
            angle = angle - T::TAU;
        }
    } else if angle < T::ZERO {
        angle = angle + T::TAU;
    }
    angle
}
pub(super) fn directed_span<T: FloatScalar>(start: T, end: T, clockwise: bool) -> T {
    if clockwise {
        -((start - end).rem_euclid(T::TAU))
    } else {
        (end - start).rem_euclid(T::TAU)
    }
}
