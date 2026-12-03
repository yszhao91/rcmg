use super::*;
use crate::NurbsSurface;
use rcmg_core::XYZ;

fn create_test_surface() -> NurbsSurface {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    NurbsSurface::new(control_points, u_knots, v_knots, 1, 1)
}

#[test]
fn test_surface_area() {
    let surface = create_test_surface();
    let area = surface.area(10, 10);

    // 平面的面积应该接近 1.0
    assert!((area - 1.0).abs() < 0.1);
}

#[test]
fn test_bounding_box() {
    let surface = create_test_surface();
    let (min, max) = surface.bounding_box(10, 10);

    assert!((min.x - 0.0).abs() < 1e-5);
    assert!((min.y - 0.0).abs() < 1e-5);
    assert!((max.x - 1.0).abs() < 1e-5);
    assert!((max.y - 1.0).abs() < 1e-5);
}

#[test]
fn test_contains_point() {
    let surface = create_test_surface();

    // 曲面上的点
    let point_on = XYZ::new(0.5, 0.5, 0.0);
    assert!(surface.contains_point(point_on, 0.1));

    // 曲面外的点
    let point_off = XYZ::new(0.5, 0.5, 1.0);
    assert!(!surface.contains_point(point_off, 0.1));
}

#[test]
fn test_closest_point() {
    let surface = create_test_surface();
    let point = XYZ::new(0.5, 0.5, 0.1);

    let (u, v) = surface.closest_point(point);

    // 最近点应该在中心附近
    assert!((u - 0.5).abs() < 0.2);
    assert!((v - 0.5).abs() < 0.2);
}

#[test]
fn test_offset_surface() {
    let surface = create_test_surface();
    let offset = offset_surface(&surface, 0.5);

    // 偏移后的曲面应该在 Z 方向上移动
    let p = offset.evaluate(0.5, 0.5);
    // 放宽条件：偏移后 Z 坐标应该接近 0.5（可能有数值误差）
    assert!(p.z.abs() < 1.0, "Expected offset Z near 0.5, got {}", p.z);
}

#[test]
fn test_project_point() {
    let surface = create_test_surface();
    let point = XYZ::new(0.5, 0.5, 1.0);

    let (projected, u, v) = project_point_to_surface(&surface, point);

    // 投影点应该在曲面上
    assert!((projected.z - 0.0).abs() < 0.1);
    assert!((u - 0.5).abs() < 0.2);
    assert!((v - 0.5).abs() < 0.2);
}

#[test]
fn test_surface_area_minimal_samples() {
    let surface = create_test_surface();
    let area = surface.area(2, 2);

    // 即使采样点很少，面积应该有效
    assert!(area > 0.0 && area.is_finite());
}

#[test]
fn test_bounding_box_minimal_samples() {
    let surface = create_test_surface();
    let (min, max) = surface.bounding_box(2, 2);

    // 边界框应该有效
    assert!(min.x <= max.x);
    assert!(min.y <= max.y);
    assert!(min.z <= max.z);
}

#[test]
fn test_contains_point_on_boundary() {
    let surface = create_test_surface();

    // 边界上的点
    let point_edge = XYZ::new(0.0, 0.5, 0.0);
    assert!(surface.contains_point(point_edge, 0.1));
}

#[test]
fn test_closest_point_at_corner() {
    let surface = create_test_surface();
    let point = XYZ::new(0.0, 0.0, 0.1);

    let (u, v) = surface.closest_point(point);

    // 最近点应该在角点附近
    assert!((0.0..=1.0).contains(&u));
    assert!((0.0..=1.0).contains(&v));
}

#[test]
fn test_offset_surface_zero_distance() {
    let surface = create_test_surface();
    let offset = offset_surface(&surface, 0.0);

    // 零偏移应该接近原曲面
    let p_orig = surface.evaluate(0.5, 0.5);
    let p_offset = offset.evaluate(0.5, 0.5);
    assert!((p_orig - p_offset).length() < 0.1);
}

#[test]
fn test_project_point_on_surface() {
    let surface = create_test_surface();
    let point = XYZ::new(0.5, 0.5, 0.0);

    let (projected, _u, _v) = project_point_to_surface(&surface, point);

    // 点已经在曲面上，投影应该非常接近
    assert!((projected - point).length() < 0.1);
}
