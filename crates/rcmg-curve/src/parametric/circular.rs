//! 圆/圆弧基向量与定向弧跨；保原端点及数值合同。
use crate::CurveJet;
use core::f32::consts::TAU;
use rcmg_core::XYZ;
pub(super) fn circular_axes(
    center: XYZ<f32>,
    rim: XYZ<f32>,
    normal: XYZ<f32>,
) -> (XYZ<f32>, XYZ<f32>) {
    let radial = rim - center;
    let unit_normal = normal / normal.length().max(1.0e-8);
    let perpendicular = unit_normal.cross(radial);
    (
        radial,
        perpendicular / perpendicular.length().max(1.0e-8) * radial.length(),
    )
}
pub(super) fn circular_point(
    center: XYZ<f32>,
    rim: XYZ<f32>,
    normal: XYZ<f32>,
    angle: f32,
) -> XYZ<f32> {
    let (u, v) = circular_axes(center, rim, normal);
    center + u * angle.cos() + v * angle.sin()
}
pub(super) fn circular_jet(
    center: XYZ<f32>,
    rim: XYZ<f32>,
    normal: XYZ<f32>,
    angle: f32,
    scale: f32,
) -> CurveJet {
    let (u, v) = circular_axes(center, rim, normal);
    CurveJet {
        point: center + u * angle.cos() + v * angle.sin(),
        first: (-u * angle.sin() + v * angle.cos()) * scale,
        second: (-u * angle.cos() - v * angle.sin()) * scale * scale,
    }
}
pub(super) fn circular_arc_span(
    center: XYZ<f32>,
    start: XYZ<f32>,
    end: XYZ<f32>,
    normal: XYZ<f32>,
    clockwise: bool,
) -> f32 {
    let (u, v) = circular_axes(center, start, normal);
    let relative = end - center;
    let radius_squared = u.dot(u).max(1.0e-8);
    let mut angle = (relative.dot(v) / radius_squared).atan2(relative.dot(u) / radius_squared);
    if clockwise {
        if angle > 0.0 {
            angle -= TAU;
        }
    } else if angle < 0.0 {
        angle += TAU;
    }
    angle
}
pub(super) fn directed_span(start: f32, end: f32, clockwise: bool) -> f32 {
    if clockwise {
        -((start - end).rem_euclid(TAU))
    } else {
        (end - start).rem_euclid(TAU)
    }
}
