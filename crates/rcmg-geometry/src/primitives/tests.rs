use super::*;

#[test]
fn test_line3_point_at() {
    let line: Line3<f32> = Line3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));

    let point = line.point_at(2.0);
    assert_eq!(point, XYZ::new(2.0, 0.0, 0.0));
}

#[test]
fn test_line3_distance_to_point() {
    let line: Line3<f32> = Line3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));

    let point = XYZ::new(1.0, 3.0, 0.0);
    let distance = line.distance_to_point(point);

    assert!((distance - 3.0).abs() < 1e-6);
}

#[test]
fn test_plane3_distance_to_point() {
    let plane = Plane3::from_normal_distance(XYZ::new(0.0, 1.0, 0.0), 0.0);

    let distance = plane.distance_to_point(XYZ::new(0.0, 5.0, 0.0));
    assert!((distance - 5.0).abs() < 1e-6);
}

#[test]
fn test_plane3_from_points() {
    let p1 = XYZ::new(0.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 0.0, 0.0);
    let p3 = XYZ::new(0.0, 1.0, 0.0);

    let plane = Plane3::from_points(p1, p2, p3);

    assert!(plane.contains_point(p1, 1e-6));
    assert!(plane.contains_point(p2, 1e-6));
    assert!(plane.contains_point(p3, 1e-6));
}

#[test]
fn test_circle3_circumference() {
    let circle = Circle3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), 1.0);

    let circumference = circle.circumference();
    assert!((circumference - 2.0 * core::f32::consts::PI).abs() < 1e-6);
}

#[test]
fn test_circle3_area() {
    let circle = Circle3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), 2.0);

    let area = circle.area();
    assert!((area - 4.0 * core::f32::consts::PI).abs() < 1e-6);
}

#[test]
fn test_circle3_point_at() {
    let circle = Circle3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), 1.0);

    let point = circle.point_at(0.0);
    // 点应该在圆上，距离圆心为半径
    let dist = (point - circle.center).length();
    assert!((dist - 1.0).abs() < 1e-6);
}

#[test]
fn test_line3_from_points() {
    let p1 = XYZ::new(0.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 0.0, 0.0);

    let line: Line3<f32> = Line3::from_points(p1, p2);

    assert_eq!(line.origin, p1);
    assert!((line.direction - XYZ::new(1.0, 0.0, 0.0)).length() < 1e-6);
}

#[test]
fn test_plane3_project_point() {
    let plane = Plane3::from_normal_distance(XYZ::new(0.0, 1.0, 0.0), 0.0);

    let point = XYZ::new(1.0, 5.0, 2.0);
    let projected = plane.project_point(point);

    assert!((projected.x - 1.0).abs() < 1e-6);
    assert!((projected.y - 0.0).abs() < 1e-6);
    assert!((projected.z - 2.0).abs() < 1e-6);
}

#[test]
fn test_line3_project_point() {
    let line: Line3<f32> = Line3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));

    let point = XYZ::new(2.0, 3.0, 0.0);
    let projected = line.project_point(point);

    assert!((projected.x - 2.0).abs() < 1e-6);
    assert!((projected.y - 0.0).abs() < 1e-6);
    assert!((projected.z - 0.0).abs() < 1e-6);
}

#[test]
fn test_line3_point_on_line() {
    let line: Line3<f32> = Line3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let point = XYZ::new(5.0, 0.0, 0.0);
    assert!((line.distance_to_point(point) - 0.0).abs() < 1e-6);
}

#[test]
fn test_line3_negative_t() {
    let line: Line3<f32> = Line3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let point = line.point_at(-2.0);
    assert_eq!(point, XYZ::new(-2.0, 0.0, 0.0));
}

#[test]
fn test_plane3_point_on_plane() {
    let plane = Plane3::from_normal_distance(XYZ::new(0.0, 1.0, 0.0), 0.0);
    let point = XYZ::new(5.0, 0.0, 3.0);
    assert!((plane.distance_to_point(point) - 0.0).abs() < 1e-6);
}

#[test]
fn test_plane3_negative_distance() {
    let plane = Plane3::from_normal_distance(XYZ::new(0.0, 1.0, 0.0), 0.0);
    let point = XYZ::new(0.0, -5.0, 0.0);
    // distance_to_point 返回有向距离，负值表示在法线反方向
    assert!((plane.distance_to_point(point) + 5.0).abs() < 1e-6);
}

#[test]
fn test_circle3_zero_radius() {
    let circle = Circle3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), 0.0);
    assert!((circle.circumference() - 0.0).abs() < 1e-6);
    assert!((circle.area() - 0.0).abs() < 1e-6);
}

#[test]
fn test_circle3_point_at_zero() {
    let circle = Circle3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), 1.0);
    let point = circle.point_at(0.0);
    // 点应该在圆上，距离圆心为半径
    assert!((point.length() - 1.0).abs() < 1e-6);
}

#[test]
fn test_circle3_point_at_full_rotation() {
    let circle = Circle3::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0), 1.0);
    let point0 = circle.point_at(0.0);
    let point_full = circle.point_at(2.0 * std::f32::consts::PI);
    // 完整旋转后应该回到起点
    assert!((point0.x - point_full.x).abs() < 1e-5);
    assert!((point0.y - point_full.y).abs() < 1e-5);
    assert!((point0.z - point_full.z).abs() < 1e-5);
}

#[test]
fn test_line3_from_same_points() {
    let p1 = XYZ::new(1.0, 2.0, 3.0);
    let p2 = XYZ::new(1.0, 2.0, 3.0);
    let line: Line3<f32> = Line3::from_points(p1, p2);
    // 方向向量为零向量归一化后为 NaN
    assert!(line.direction.x.is_nan() || line.direction.y.is_nan() || line.direction.z.is_nan());
}
