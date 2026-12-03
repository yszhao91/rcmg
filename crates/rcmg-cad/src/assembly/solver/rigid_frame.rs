//! 装配求解器内部的刚体坐标架运算。

use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

pub(super) fn compose_frame(first: CoordinateSystem, second: CoordinateSystem) -> CoordinateSystem {
    CoordinateSystem::new(
        first.to_global(second.origin),
        first.transform_direction(second.x_axis),
        first.transform_direction(second.y_axis),
        first.transform_direction(second.z_axis),
    )
}

pub(super) fn inverse_frame(frame: CoordinateSystem) -> CoordinateSystem {
    CoordinateSystem::new(
        XYZ::new(
            -frame.origin.dot(frame.x_axis),
            -frame.origin.dot(frame.y_axis),
            -frame.origin.dot(frame.z_axis),
        ),
        XYZ::new(frame.x_axis.x, frame.y_axis.x, frame.z_axis.x),
        XYZ::new(frame.x_axis.y, frame.y_axis.y, frame.z_axis.y),
        XYZ::new(frame.x_axis.z, frame.y_axis.z, frame.z_axis.z),
    )
}

pub(super) fn frame_residual(first: CoordinateSystem, second: CoordinateSystem) -> f32 {
    (first.origin - second.origin)
        .length()
        .max((first.x_axis - second.x_axis).length())
        .max((first.y_axis - second.y_axis).length())
        .max((first.z_axis - second.z_axis).length())
}
