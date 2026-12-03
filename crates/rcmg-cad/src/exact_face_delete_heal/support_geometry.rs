//! 非轴参数解析支撑面的等价判定。

use rcmg_surface::{SphericalSurface, ToroidalSurface};

pub(super) fn same_sphere(
    first: SphericalSurface<f32>,
    second: SphericalSurface<f32>,
    tolerance: f32,
) -> bool {
    (first.center - second.center).length() <= tolerance
        && (first.radius - second.radius).abs() <= tolerance
}

pub(super) fn same_torus(
    first: ToroidalSurface<f32>,
    second: ToroidalSurface<f32>,
    tolerance: f32,
) -> bool {
    let first_axis = first.axis.normalize();
    let second_axis = second.axis.normalize();
    (first.center - second.center).length() <= tolerance
        && first_axis.dot(second_axis).abs() >= 1.0 - tolerance * 8.0
        && (first.major_radius - second.major_radius).abs() <= tolerance
        && (first.minor_radius - second.minor_radius).abs() <= tolerance
}
