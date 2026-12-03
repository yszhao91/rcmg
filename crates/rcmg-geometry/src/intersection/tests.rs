use super::*;
use crate::{Plane, Point3};

#[test]
fn test_ray_plane() {
    let ray = Ray::new(XYZ::new(0.0, 0.0, -5.0), XYZ::new(0.0, 0.0, 1.0));
    let plane = Plane::xy();

    let t = ray_plane(&ray, &plane);
    assert!(t.is_some());
    assert!((t.unwrap() - 5.0).abs() < 1e-6);
}

#[test]
fn test_ray_plane_parallel() {
    let ray = Ray::new(XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0));
    let plane = Plane::xy();

    let t = ray_plane(&ray, &plane);
    assert!(t.is_none());
}

#[test]
fn test_ray_aabb() {
    let ray = Ray::new(XYZ::new(-5.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));

    let t = ray_aabb(&ray, &aabb);
    assert!(t.is_some());
    assert!((t.unwrap() - 4.0).abs() < 1e-5);
}

#[test]
fn test_aabb_aabb() {
    let aabb1 = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let aabb2 = AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));
    let aabb3 = AABB::from_min_max(XYZ::new(2.0, 2.0, 2.0), XYZ::new(3.0, 3.0, 3.0));

    assert!(aabb_aabb(&aabb1, &aabb2));
    assert!(!aabb_aabb(&aabb1, &aabb3));
}

#[test]
fn test_plane_plane() {
    let plane1 = Plane::xy(); // Z = 0
    let plane2 = Plane::xz(); // Y = 0

    let result = plane_plane(&plane1, &plane2);
    assert!(result.is_some());

    let (_origin, direction) = result.unwrap();
    // 相交线应该沿 X 轴
    assert!((direction.x.abs() - 1.0).abs() < 1e-6 || direction.x.abs() < 1e-6);
    assert!(direction.y.abs() < 1e-6);
    assert!(direction.z.abs() < 1e-6 || (direction.z.abs() - 1.0).abs() < 1e-6);
}

#[test]
fn test_plane_plane_parallel() {
    let plane1 = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let plane2 = Plane::new(XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 0.0, 1.0));

    let result = plane_plane(&plane1, &plane2);
    assert!(result.is_none());
}

// ========== 边界条件测试 ==========

#[test]
fn test_ray_plane_on_plane() {
    // 射线起点在平面上
    let ray = Ray::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));
    let plane = Plane::xy();
    let t = ray_plane(&ray, &plane);
    assert!(t.is_some());
    assert!(t.unwrap().abs() < 1e-6);
}

#[test]
fn test_ray_plane_behind() {
    // 射线背向平面
    let ray = Ray::new(XYZ::new(0.0, 0.0, 5.0), XYZ::new(0.0, 0.0, 1.0));
    let plane = Plane::xy();
    assert!(ray_plane(&ray, &plane).is_none());
}

#[test]
fn test_ray_aabb_inside() {
    // 射线起点在 AABB 内部
    let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let t = ray_aabb(&ray, &aabb);
    assert!(t.is_some());
    // 起点在内部时，t 应该是到边界的距离
    assert!(t.unwrap() >= 0.0);
}

#[test]
fn test_ray_aabb_on_surface() {
    // 射线起点在 AABB 表面
    let ray = Ray::new(XYZ::new(-1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let t = ray_aabb(&ray, &aabb);
    assert!(t.is_some());
    assert!(t.unwrap().abs() < 1e-6);
}

#[test]
fn test_ray_aabb_miss() {
    // 射线不相交 AABB
    let ray = Ray::new(XYZ::new(-5.0, 5.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(ray_aabb(&ray, &aabb).is_none());
}

#[test]
fn test_aabb_aabb_touching() {
    // 两个 AABB 边界接触
    let aabb1 = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    let aabb2 = AABB::from_min_max(XYZ::new(1.0, -1.0, -1.0), XYZ::new(3.0, 1.0, 1.0));
    assert!(aabb_aabb(&aabb1, &aabb2));
}

#[test]
fn test_aabb_aabb_contained() {
    // 一个 AABB 完全包含另一个
    let aabb1 = AABB::from_min_max(XYZ::new(-2.0, -2.0, -2.0), XYZ::new(2.0, 2.0, 2.0));
    let aabb2 = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(aabb_aabb(&aabb1, &aabb2));
}

#[test]
fn test_aabb_aabb_same() {
    // 两个相同的 AABB
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(aabb_aabb(&aabb, &aabb));
}

#[test]
fn test_plane_plane_perpendicular() {
    // 两个垂直平面相交
    let plane1 = Plane::xy(); // Z = 0
    let plane2 = Plane::yz(); // X = 0
    let result = plane_plane(&plane1, &plane2);
    assert!(result.is_some());
    let (origin, direction) = result.unwrap();
    // 相交线应该沿 Y 轴
    assert!(origin.z.abs() < 1e-6);
    assert!(origin.x.abs() < 1e-6);
    assert!(direction.x.abs() < 1e-6);
    assert!((direction.y.abs() - 1.0).abs() < 1e-6);
    assert!(direction.z.abs() < 1e-6);
}

#[test]
fn test_plane_plane_same() {
    // 两个相同的平面（平行且重合）
    let plane1 = Plane::xy();
    let plane2 = Plane::xy();
    assert!(plane_plane(&plane1, &plane2).is_none());
}

// ========== 新增相交测试 ==========

#[test]
fn test_ray_sphere() {
    let ray = Ray::new(XYZ::new(-5.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0);

    let t = ray_sphere(&ray, &sphere);
    assert!(t.is_some());
    assert!((t.unwrap() - 3.0).abs() < 1e-5);
}

#[test]
fn test_ray_sphere_miss() {
    let ray = Ray::new(XYZ::new(-5.0, 5.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0);
    assert!(ray_sphere(&ray, &sphere).is_none());
}

#[test]
fn test_ray_triangle() {
    let triangle = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(0.0, 2.0, 0.0),
    );

    let ray = Ray::new(XYZ::new(0.5, 0.5, -1.0), XYZ::new(0.0, 0.0, 1.0));
    let t = ray_triangle(&ray, &triangle);
    assert!(t.is_some());
    assert!((t.unwrap() - 1.0).abs() < 1e-5);
}

#[test]
fn test_ray_triangle_miss() {
    let triangle = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(0.0, 2.0, 0.0),
    );

    let ray = Ray::new(XYZ::new(5.0, 5.0, -1.0), XYZ::new(0.0, 0.0, 1.0));
    assert!(ray_triangle(&ray, &triangle).is_none());
}

#[test]
fn test_sphere_sphere() {
    let s1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let s2 = Sphere::new(Point3::new(1.5, 0.0, 0.0), 1.0);
    assert!(sphere_sphere(&s1, &s2));

    let s3 = Sphere::new(Point3::new(5.0, 0.0, 0.0), 1.0);
    assert!(!sphere_sphere(&s1, &s3));
}

#[test]
fn test_sphere_aabb() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.5);
    let aabb = AABB::from_min_max(XYZ::new(1.0, -0.5, -0.5), XYZ::new(2.0, 0.5, 0.5));
    assert!(sphere_aabb(&sphere, &aabb));

    let aabb2 = AABB::from_min_max(XYZ::new(5.0, 0.0, 0.0), XYZ::new(6.0, 1.0, 1.0));
    assert!(!sphere_aabb(&sphere, &aabb2));
}

#[test]
fn test_segment_plane() {
    let start = XYZ::new(0.0, 0.0, -1.0);
    let end = XYZ::new(0.0, 0.0, 1.0);
    let plane = Plane::xy();

    let t = segment_plane(start, end, &plane);
    assert!(t.is_some());
    assert!((t.unwrap() - 0.5).abs() < 1e-5);
}

#[test]
fn test_segment_sphere() {
    let start = XYZ::new(-5.0, 0.0, 0.0);
    let end = XYZ::new(5.0, 0.0, 0.0);
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0);
    assert!(segment_sphere(start, end, &sphere));

    let start2 = XYZ::new(-5.0, 5.0, 0.0);
    let end2 = XYZ::new(5.0, 5.0, 0.0);
    assert!(!segment_sphere(start2, end2, &sphere));
}

#[test]
fn test_segment_aabb() {
    let start = XYZ::new(-5.0, 0.0, 0.0);
    let end = XYZ::new(5.0, 0.0, 0.0);
    let aabb = AABB::from_min_max(XYZ::new(-1.0, -1.0, -1.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(segment_aabb(start, end, &aabb));

    let start2 = XYZ::new(-5.0, 5.0, 0.0);
    let end2 = XYZ::new(5.0, 5.0, 0.0);
    assert!(!segment_aabb(start2, end2, &aabb));
}
