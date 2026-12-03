use super::*;
use approx::assert_relative_eq;

#[test]
fn test_cylinder_creation() {
    let base = Point3::new(0.0, 0.0, 0.0);
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let cylinder = Cylinder::new(base, axis, 1.0, 2.0);

    assert_eq!(cylinder.base, base);
    assert_eq!(cylinder.axis, axis);
    assert_eq!(cylinder.radius, 1.0);
    assert_eq!(cylinder.height, 2.0);
}

#[test]
fn test_cylinder_along_z() {
    let center = Point3::new(0.0, 0.0, 1.0);
    let cylinder = Cylinder::along_z(center, 1.0, 2.0);

    assert_eq!(cylinder.base, Point3::new(0.0, 0.0, 0.0));
    assert_eq!(cylinder.axis, Vec3::new(0.0, 0.0, 1.0));
    assert_eq!(cylinder.radius, 1.0);
    assert_eq!(cylinder.height, 2.0);
}

#[test]
fn test_cylinder_top() {
    let base = Point3::new(0.0, 0.0, 0.0);
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let cylinder = Cylinder::new(base, axis, 1.0, 2.0);

    assert_eq!(cylinder.top(), Point3::new(0.0, 0.0, 2.0));
}

#[test]
fn test_cylinder_volume() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 0.0), 1.0, 2.0);
    let expected = core::f32::consts::PI * 1.0 * 1.0 * 2.0;
    assert_relative_eq!(cylinder.volume(), expected, epsilon = 1e-6);
}

#[test]
fn test_cylinder_lateral_area() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 0.0), 1.0, 2.0);
    let expected = 2.0 * core::f32::consts::PI * 1.0 * 2.0;
    assert_relative_eq!(cylinder.lateral_area(), expected, epsilon = 1e-6);
}

#[test]
fn test_cylinder_surface_area() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 0.0), 1.0, 2.0);
    let expected = 2.0 * core::f32::consts::PI * 1.0 * (1.0 + 2.0);
    assert_relative_eq!(cylinder.surface_area(), expected, epsilon = 1e-6);
}

#[test]
fn test_cylinder_contains_point() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);

    // 点在圆柱体内
    assert!(cylinder.contains_point(&Point3::new(0.0, 0.0, 1.0)));
    assert!(cylinder.contains_point(&Point3::new(0.5, 0.0, 1.0)));

    // 点在圆柱体外（径向）
    assert!(!cylinder.contains_point(&Point3::new(1.5, 0.0, 1.0)));

    // 点在圆柱体外（高度）
    assert!(!cylinder.contains_point(&Point3::new(0.0, 0.0, -0.5)));
    assert!(!cylinder.contains_point(&Point3::new(0.0, 0.0, 2.5)));
}

#[test]
fn test_cylinder_closest_point_inside() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(0.0, 0.0, 1.0);
    let closest = cylinder.closest_point(&point);

    // 点在中心，最近点应该在底面
    assert_relative_eq!(closest.z(), 0.0, epsilon = 1e-6);
}

#[test]
fn test_cylinder_closest_point_outside_radial() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(2.0, 0.0, 1.0);
    let closest = cylinder.closest_point(&point);

    // 最近点应该在侧面
    assert_relative_eq!(closest.x(), 1.0, epsilon = 1e-6);
    assert_relative_eq!(closest.y(), 0.0, epsilon = 1e-6);
    assert_relative_eq!(closest.z(), 1.0, epsilon = 1e-6);
}

#[test]
fn test_cylinder_distance_to_point() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);

    // 点在圆柱体外
    let point = Point3::new(2.0, 0.0, 1.0);
    assert_relative_eq!(cylinder.distance_to_point(&point), 1.0, epsilon = 1e-6);
}

#[test]
fn test_cylinder_zero_radius() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 0.0), 0.0, 2.0);
    assert_eq!(cylinder.radius, 0.0);
    assert_relative_eq!(cylinder.volume(), 0.0, epsilon = 1e-6);
    assert_relative_eq!(cylinder.lateral_area(), 0.0, epsilon = 1e-6);
}

#[test]
fn test_cylinder_zero_height() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 0.0), 1.0, 0.0);
    assert_eq!(cylinder.height, 0.0);
    assert_relative_eq!(cylinder.volume(), 0.0, epsilon = 1e-6);
    assert_relative_eq!(cylinder.lateral_area(), 0.0, epsilon = 1e-6);
}

#[test]
fn test_cylinder_contains_point_on_base() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(0.5, 0.0, 0.0);
    assert!(cylinder.contains_point(&point));
}

#[test]
fn test_cylinder_contains_point_on_top() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(0.5, 0.0, 2.0);
    assert!(cylinder.contains_point(&point));
}

#[test]
fn test_cylinder_contains_point_on_side() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(1.0, 0.0, 1.0);
    assert!(cylinder.contains_point(&point));
}

#[test]
fn test_cylinder_closest_point_on_axis() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(0.0, 0.0, 1.0);
    let closest = cylinder.closest_point(&point);
    let dist = closest.distance(&point);
    assert!(dist > 0.0);
}

#[test]
fn test_cylinder_closest_point_above() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(2.0, 0.0, 3.0);
    let closest = cylinder.closest_point(&point);
    // 点在顶面上方且径向外侧，最近点应该在顶面边缘
    let dist = closest.distance(&cylinder.top());
    assert!(dist <= 1.0 + 1e-6);
}

#[test]
fn test_cylinder_closest_point_below() {
    let cylinder = Cylinder::along_z(Point3::new(0.0, 0.0, 1.0), 1.0, 2.0);
    let point = Point3::new(2.0, 0.0, -1.0);
    let closest = cylinder.closest_point(&point);
    // 点在底面下方且径向外侧，最近点应该在底面边缘
    let dist = closest.distance(&cylinder.base);
    assert!(dist <= 1.0 + 1e-6);
}
