//! 装配解析几何数据的统一刚体变换。

use rcmg_geometry::CoordinateSystem;

use super::GeometryData;

/// 将局部配合几何变换到给定坐标系，长度和角度参数保持不变。
pub fn transform_geometry_data(
    geometry: &GeometryData, transform: &CoordinateSystem,
) -> GeometryData {
    match geometry {
        GeometryData::Plane { origin, normal } => GeometryData::Plane {
            origin: transform.to_global(*origin), normal: transform.transform_direction(*normal),
        },
        GeometryData::Cylinder { axis_origin, axis_direction, radius } => GeometryData::Cylinder {
            axis_origin: transform.to_global(*axis_origin),
            axis_direction: transform.transform_direction(*axis_direction), radius: *radius,
        },
        GeometryData::Cone { apex, axis_direction, half_angle } => GeometryData::Cone {
            apex: transform.to_global(*apex),
            axis_direction: transform.transform_direction(*axis_direction), half_angle: *half_angle,
        },
        GeometryData::Sphere { center, radius } => GeometryData::Sphere {
            center: transform.to_global(*center), radius: *radius,
        },
        GeometryData::Torus { center, axis_direction, major_radius, minor_radius } => GeometryData::Torus {
            center: transform.to_global(*center),
            axis_direction: transform.transform_direction(*axis_direction),
            major_radius: *major_radius, minor_radius: *minor_radius,
        },
        GeometryData::SurfaceSample { point, normal, normal_curvature } => {
            GeometryData::SurfaceSample {
                point: transform.to_global(*point),
                normal: transform.transform_direction(*normal),
                normal_curvature: *normal_curvature,
            }
        }
        GeometryData::Line { origin, direction } => GeometryData::Line {
            origin: transform.to_global(*origin), direction: transform.transform_direction(*direction),
        },
        GeometryData::Circle { center, normal, radius } => GeometryData::Circle {
            center: transform.to_global(*center), normal: transform.transform_direction(*normal),
            radius: *radius,
        },
        GeometryData::Point { position } => GeometryData::Point {
            position: transform.to_global(*position),
        },
        GeometryData::Axis { origin, direction } => GeometryData::Axis {
            origin: transform.to_global(*origin), direction: transform.transform_direction(*direction),
        },
    }
}
