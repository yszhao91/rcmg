//! 原CAD中误放的Geometry测试；保留原输入和断言，调用唯一Owner。
use approx::assert_relative_eq;
use rcmg_core::XYZ;
use rcmg_geometry::{Point3, Triangle3, distance};
#[test]
fn test_triangle_area() {
    let v0 = XYZ::new(0.0, 0.0, 0.0);
    let v1 = XYZ::new(1.0, 0.0, 0.0);
    let v2 = XYZ::new(0.0, 1.0, 0.0);

    let area = Triangle3::new(
        Point3::new(v0.x, v0.y, v0.z),
        Point3::new(v1.x, v1.y, v1.z),
        Point3::new(v2.x, v2.y, v2.z),
    )
    .area();
    assert_relative_eq!(area, 0.5, epsilon = 1e-5);
}
#[test]
fn test_distance() {
    let p0 = XYZ::new(0.0, 0.0, 0.0);
    let p1 = XYZ::new(3.0, 4.0, 0.0);

    let dist = distance::point_to_point(p0, p1);
    assert_relative_eq!(dist, 5.0, epsilon = 1e-5);
}
#[test]
fn test_distance_point_to_plane() {
    use rcmg_geometry::Plane;
    let point = XYZ::new(0.0, 0.0, 5.0);
    let plane = Plane::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));

    let dist = distance::point_to_plane(point, &plane);
    assert_relative_eq!(dist, 5.0, epsilon = 1e-5);
}
#[test]
fn test_distance_point_to_segment() {
    let point = XYZ::new(0.5, 1.0, 0.0);
    let seg_start = XYZ::new(0.0, 0.0, 0.0);
    let seg_end = XYZ::new(1.0, 0.0, 0.0);

    let dist = distance::point_to_segment(point, seg_start, seg_end);
    assert_relative_eq!(dist, 1.0, epsilon = 1e-5);
}
#[test]
fn test_triangle_area_degenerate() {
    // 边界条件：退化三角形（三点共线）
    let v0 = XYZ::new(0.0, 0.0, 0.0);
    let v1 = XYZ::new(1.0, 0.0, 0.0);
    let v2 = XYZ::new(2.0, 0.0, 0.0);

    let area = Triangle3::new(
        Point3::new(v0.x, v0.y, v0.z),
        Point3::new(v1.x, v1.y, v1.z),
        Point3::new(v2.x, v2.y, v2.z),
    )
    .area();
    assert_relative_eq!(area, 0.0, epsilon = 1e-5);
}
#[test]
fn test_triangle_area_zero() {
    // 边界条件：零面积三角形（重合点）
    let v0 = XYZ::new(0.0, 0.0, 0.0);
    let v1 = XYZ::new(0.0, 0.0, 0.0);
    let v2 = XYZ::new(0.0, 0.0, 0.0);

    let area = Triangle3::new(
        Point3::new(v0.x, v0.y, v0.z),
        Point3::new(v1.x, v1.y, v1.z),
        Point3::new(v2.x, v2.y, v2.z),
    )
    .area();
    assert_eq!(area, 0.0);
}
#[test]
fn test_distance_zero() {
    // 边界条件：零距离
    let p0 = XYZ::new(1.0, 2.0, 3.0);
    let p1 = XYZ::new(1.0, 2.0, 3.0);

    let dist = distance::point_to_point(p0, p1);
    assert_eq!(dist, 0.0);
}
#[test]
fn test_distance_point_to_segment_on_segment() {
    // 边界条件：点在线段上
    let point = XYZ::new(0.5, 0.0, 0.0);
    let seg_start = XYZ::new(0.0, 0.0, 0.0);
    let seg_end = XYZ::new(1.0, 0.0, 0.0);

    let dist = distance::point_to_segment(point, seg_start, seg_end);
    assert_relative_eq!(dist, 0.0, epsilon = 1e-5);
}
#[test]
fn test_distance_point_to_plane_on_plane() {
    // 边界条件：点在平面上
    use rcmg_geometry::Plane;
    let point = XYZ::new(1.0, 2.0, 0.0);
    let plane = Plane::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));

    let dist = distance::point_to_plane(point, &plane);
    assert_relative_eq!(dist, 0.0, epsilon = 1e-5);
}
