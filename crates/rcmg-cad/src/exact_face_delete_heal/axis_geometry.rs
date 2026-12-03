//! 轴对称解析包络共用的几何判定。

use rcmg_core::XYZ;
use rcmg_surface::{ConicalSurface, CylindricalSurface};

pub(super) fn same_cylinder(
    first: CylindricalSurface<f32>,
    second: CylindricalSurface<f32>,
    tolerance: f32,
) -> bool {
    let Some(first_axis) = unit(first.axis) else {
        return false;
    };
    let Some(second_axis) = unit(second.axis) else {
        return false;
    };
    let delta = second.origin - first.origin;
    (first.radius - second.radius).abs() <= tolerance
        && first_axis.dot(second_axis).abs() >= 1.0 - tolerance * 8.0
        && (delta - first_axis * delta.dot(first_axis)).length() <= tolerance
}

pub(super) fn same_cone(
    first: ConicalSurface<f32>,
    second: ConicalSurface<f32>,
    tolerance: f32,
) -> bool {
    let Some(first_axis) = unit(first.axis) else {
        return false;
    };
    let Some(second_axis) = unit(second.axis) else {
        return false;
    };
    (first.apex - second.apex).length() <= tolerance
        && first_axis.dot(second_axis) >= 1.0 - tolerance * 8.0
        && (first.half_angle - second.half_angle).abs() <= tolerance
}

pub(super) fn perpendicular(axis: XYZ<f32>) -> Option<XYZ<f32>> {
    let seed = if axis.x.abs() <= axis.y.abs() && axis.x.abs() <= axis.z.abs() {
        XYZ::new(1.0, 0.0, 0.0)
    } else if axis.y.abs() <= axis.z.abs() {
        XYZ::new(0.0, 1.0, 0.0)
    } else {
        XYZ::new(0.0, 0.0, 1.0)
    };
    unit(axis.cross(seed))
}

pub(super) fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-8 && length.is_finite()).then(|| value / length)
}
