//! 原模块测试，仅随类型机械迁移。

use super::*;
use rcmg_core::{XY, XYZ};

// Axis2 测试
#[test]
fn test_axis2_creation() {
    let axis = Axis2::new(XY::new(1.0_f32, 2.0), XY::new(2.0, 0.0));
    assert_eq!(axis.origin, XY::new(1.0, 2.0));
    assert_eq!(axis.direction, XY::new(1.0, 0.0)); // 归一化
}

#[test]
fn test_axis2_from_points() {
    let axis = Axis2::from_points(XY::new(0.0_f32, 0.0), XY::new(3.0, 4.0));
    assert_eq!(axis.origin, XY::new(0.0, 0.0));
    assert!((axis.direction.x - 0.6).abs() < 1e-6);
    assert!((axis.direction.y - 0.8).abs() < 1e-6);
}

#[test]
fn test_axis2_standard_axes() {
    let x = Axis2::<f32>::x_axis();
    assert_eq!(x.direction, XY::new(1.0, 0.0));

    let y = Axis2::<f32>::y_axis();
    assert_eq!(y.direction, XY::new(0.0, 1.0));
}

#[test]
fn test_axis2_point_at() {
    let axis = Axis2::x_axis();
    assert_eq!(axis.point_at(5.0), XY::new(5.0, 0.0));
    assert_eq!(axis.point_at(-3.0), XY::new(-3.0, 0.0));
}

#[test]
fn test_axis2_distance_to_point() {
    let axis = Axis2::<f32>::x_axis();
    let point = XY::new(5.0_f32, 3.0);
    let distance = axis.distance_to_point(point);
    assert!((distance - 3.0).abs() < 1e-6);
}

#[test]
fn test_axis2_project_point() {
    let axis = Axis2::<f32>::x_axis();
    let point = XY::new(5.0, 3.0);
    let projected = axis.project_point(point);
    assert_eq!(projected, XY::new(5.0, 0.0));
}

#[test]
fn test_axis2_angle() {
    let axis1 = Axis2::<f32>::x_axis();
    let axis2 = Axis2::<f32>::y_axis();
    let angle = axis1.angle(&axis2);
    assert!((angle - core::f32::consts::FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn test_axis2_is_parallel() {
    let axis1 = Axis2::<f32>::x_axis();
    let axis2 = Axis2::<f32>::x_axis();
    assert!(axis1.is_parallel(&axis2, 1e-6));

    let axis3 = Axis2::<f32>::y_axis();
    assert!(!axis1.is_parallel(&axis3, 1e-6));
}

#[test]
fn test_axis2_is_perpendicular() {
    let axis1 = Axis2::<f32>::x_axis();
    let axis2 = Axis2::<f32>::y_axis();
    assert!(axis1.is_perpendicular(&axis2, 1e-6));
}

// Axis (3D) 测试
#[test]
fn test_axis_creation() {
    let axis = Axis::new(XYZ::new(1.0, 2.0, 3.0), XYZ::new(2.0, 0.0, 0.0));
    assert_eq!(axis.location, XYZ::new(1.0, 2.0, 3.0));
    assert_eq!(axis.direction, XYZ::new(1.0, 0.0, 0.0)); // 归一化
}

#[test]
fn test_standard_axes() {
    let x = Axis::<f32>::x_axis();
    assert_eq!(x.direction, XYZ::new(1.0, 0.0, 0.0));

    let y = Axis::<f32>::y_axis();
    assert_eq!(y.direction, XYZ::new(0.0, 1.0, 0.0));

    let z = Axis::<f32>::z_axis();
    assert_eq!(z.direction, XYZ::new(0.0, 0.0, 1.0));
}

#[test]
fn test_point_at() {
    let axis = Axis::z_axis();
    assert_eq!(axis.point_at(5.0), XYZ::new(0.0, 0.0, 5.0));
    assert_eq!(axis.point_at(-3.0), XYZ::new(0.0, 0.0, -3.0));
}

#[test]
fn test_distance_to_point() {
    let axis = Axis::z_axis();
    let point = XYZ::new(3.0_f32, 4.0, 10.0);
    let distance = axis.distance_to_point(point);
    assert!((distance - 5.0_f32).abs() < 1e-6_f32);
}

#[test]
fn test_project_point() {
    let axis = Axis::z_axis();
    let point = XYZ::new(3.0, 4.0, 10.0);
    let projected = axis.project_point(point);
    assert_eq!(projected, XYZ::new(0.0, 0.0, 10.0));
}

#[test]
fn test_reversed() {
    let axis = Axis::x_axis();
    let reversed = axis.reversed();
    assert_eq!(reversed.direction, XYZ::new(-1.0, 0.0, 0.0));
}

#[test]
fn test_translated() {
    let axis = Axis::x_axis();
    let translated = axis.translated(XYZ::new(0.0, 0.0, 5.0));
    assert_eq!(translated.location, XYZ::new(0.0, 0.0, 5.0));
    assert_eq!(translated.direction, XYZ::new(1.0, 0.0, 0.0));
}
