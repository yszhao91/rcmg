use super::*;
use crate::Point3;

#[test]
fn test_point_to_point() {
    let p1 = XYZ::new(0.0, 0.0, 0.0);
    let p2 = XYZ::new(3.0, 4.0, 0.0);
    assert!((point_to_point(p1, p2) - 5.0).abs() < 1e-6);
}

#[test]
fn test_point_to_plane() {
    let plane = Plane::xy();
    let point = XYZ::new(0.0, 0.0, 5.0);
    assert!((point_to_plane(point, &plane) - 5.0).abs() < 1e-6);
}

#[test]
fn test_point_to_ray() {
    let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
    let point = XYZ::new(1.0, 3.0, 0.0);
    assert!((point_to_ray(point, &ray) - 3.0).abs() < 1e-6);
}

#[test]
fn test_point_to_aabb() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let point = XYZ::new(3.0, 0.0, 0.0);
    assert!((point_to_aabb(point, &aabb) - 2.0).abs() < 1e-6);
}

#[test]
fn test_point_to_segment() {
    let start = XYZ::new(0.0, 0.0, 0.0);
    let end = XYZ::new(2.0, 0.0, 0.0);
    let point = XYZ::new(1.0, 3.0, 0.0);
    assert!((point_to_segment(point, start, end) - 3.0).abs() < 1e-6);

    // 点在线段端点之外
    let point = XYZ::new(3.0, 0.0, 0.0);
    assert!((point_to_segment(point, start, end) - 1.0).abs() < 1e-6);
}

// ========== 边界条件测试 ==========

#[test]
fn test_point_to_point_zero_distance() {
    let p = XYZ::new(1.0, 2.0, 3.0);
    assert_eq!(point_to_point(p, p), 0.0);
}

#[test]
fn test_point_to_segment_degenerate() {
    // 退化线段（起点和终点相同）
    let start = XYZ::new(1.0, 2.0, 3.0);
    let end = start;
    let point = XYZ::new(4.0, 5.0, 6.0);
    let expected = (point - start).length();
    assert!((point_to_segment(point, start, end) - expected).abs() < 1e-6);
}

#[test]
fn test_point_to_segment_on_segment() {
    let start = XYZ::new(0.0, 0.0, 0.0);
    let end = XYZ::new(2.0, 0.0, 0.0);
    let point = XYZ::new(1.0, 0.0, 0.0);
    assert!(point_to_segment(point, start, end) < 1e-6);
}

#[test]
fn test_point_to_segment_at_start() {
    let start = XYZ::new(0.0, 0.0, 0.0);
    let end = XYZ::new(2.0, 0.0, 0.0);
    let point = start;
    assert!(point_to_segment(point, start, end) < 1e-6);
}

#[test]
fn test_point_to_segment_at_end() {
    let start = XYZ::new(0.0, 0.0, 0.0);
    let end = XYZ::new(2.0, 0.0, 0.0);
    let point = end;
    assert!(point_to_segment(point, start, end) < 1e-6);
}

#[test]
fn test_point_to_plane_on_plane() {
    let plane = Plane::xy();
    let point = XYZ::new(1.0, 2.0, 0.0);
    assert!(point_to_plane(point, &plane).abs() < 1e-6);
}

#[test]
fn test_point_to_ray_on_ray() {
    let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
    let point = XYZ::new(5.0, 0.0, 0.0);
    assert!(point_to_ray(point, &ray) < 1e-6);
}

#[test]
fn test_point_to_aabb_inside() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let point = XYZ::new(0.0, 0.0, 0.0);
    assert_eq!(point_to_aabb(point, &aabb), 0.0);
}

#[test]
fn test_point_to_aabb_on_surface() {
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let point = XYZ::new(1.0, 0.0, 0.0);
    assert!(point_to_aabb(point, &aabb) < 1e-6);
}

// ========== 新增距离函数测试 ==========

#[test]
fn test_point_to_line() {
    let line_point = XYZ::ZERO;
    let line_dir = XYZ::new(1.0, 0.0, 0.0);
    let point = XYZ::new(5.0, 3.0, 0.0);
    assert!((point_to_line(point, line_point, line_dir) - 3.0).abs() < 1e-5);
}

#[test]
fn test_point_to_triangle() {
    let triangle = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(0.0, 2.0, 0.0),
    );

    // 点在三角形上方
    let point = XYZ::new(0.5, 0.5, 1.0);
    assert!((point_to_triangle(point, &triangle) - 1.0).abs() < 1e-5);

    // 点在三角形平面内
    let point = XYZ::new(0.5, 0.5, 0.0);
    assert!(point_to_triangle(point, &triangle) < 1e-5);
}

#[test]
fn test_point_to_sphere() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0);

    // 球外
    let point = XYZ::new(5.0, 0.0, 0.0);
    assert!((point_to_sphere(point, &sphere) - 3.0).abs() < 1e-5);

    // 球面上
    let point = XYZ::new(2.0, 0.0, 0.0);
    assert!(point_to_sphere(point, &sphere).abs() < 1e-5);

    // 球内
    let point = XYZ::new(1.0, 0.0, 0.0);
    assert!((point_to_sphere(point, &sphere) + 1.0).abs() < 1e-5);
}

#[test]
fn test_segment_to_segment() {
    // 平行线段
    let a1 = XYZ::new(0.0, 0.0, 0.0);
    let a2 = XYZ::new(2.0, 0.0, 0.0);
    let b1 = XYZ::new(0.0, 1.0, 0.0);
    let b2 = XYZ::new(2.0, 1.0, 0.0);
    assert!((segment_to_segment(a1, a2, b1, b2) - 1.0).abs() < 1e-5);

    // 相交线段
    let a1 = XYZ::new(0.0, 0.0, 0.0);
    let a2 = XYZ::new(2.0, 0.0, 0.0);
    let b1 = XYZ::new(1.0, -1.0, 0.0);
    let b2 = XYZ::new(1.0, 1.0, 0.0);
    assert!(segment_to_segment(a1, a2, b1, b2) < 1e-5);
}

#[test]
fn test_line_to_line() {
    // 平行直线
    let p1 = XYZ::ZERO;
    let d1 = XYZ::new(1.0, 0.0, 0.0);
    let p2 = XYZ::new(0.0, 2.0, 0.0);
    let d2 = XYZ::new(1.0, 0.0, 0.0);
    assert!((line_to_line(p1, d1, p2, d2) - 2.0).abs() < 1e-5);

    // 异面直线
    let p1 = XYZ::ZERO;
    let d1 = XYZ::new(1.0, 0.0, 0.0);
    let p2 = XYZ::new(0.0, 1.0, 1.0);
    let d2 = XYZ::new(0.0, 1.0, 0.0);
    assert!((line_to_line(p1, d1, p2, d2) - 1.0).abs() < 1e-5);
}

#[test]
fn test_sphere_to_sphere() {
    let s1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let s2 = Sphere::new(Point3::new(5.0, 0.0, 0.0), 1.0);
    assert!((sphere_to_sphere(&s1, &s2) - 3.0).abs() < 1e-5);

    // 相交球体
    let s2 = Sphere::new(Point3::new(1.5, 0.0, 0.0), 1.0);
    assert!(sphere_to_sphere(&s1, &s2) < 1e-5);
}

#[test]
fn test_aabb_to_aabb() {
    let a = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    let b = AABB::from_min_max(XYZ::new(3.0, 0.0, 0.0), XYZ::new(4.0, 1.0, 1.0));
    assert!((aabb_to_aabb(&a, &b) - 2.0).abs() < 1e-5);

    // 相交 AABB
    let b = AABB::from_min_max(XYZ::new(0.5, 0.0, 0.0), XYZ::new(1.5, 1.0, 1.0));
    assert!(aabb_to_aabb(&a, &b) < 1e-5);
}

#[test]
fn test_point_to_segment_2d() {
    let start = XY::new(0.0, 0.0);
    let end = XY::new(2.0, 0.0);
    let point = XY::new(1.0, 3.0);
    assert!((point_to_segment_2d(point, start, end) - 3.0).abs() < 1e-5);
}
