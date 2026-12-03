use super::*;
use crate::Point3;

#[test]
fn test_project_point_to_line() {
    let point = XYZ::new(1.0, 1.0, 0.0);
    let origin = XYZ::new(0.0, 0.0, 0.0);
    let direction = XYZ::new(1.0, 0.0, 0.0);

    let projected = project_point_to_line(point, origin, direction);

    assert!((projected.x - 1.0).abs() < 1e-6);
    assert!(projected.y.abs() < 1e-6);
    assert!(projected.z.abs() < 1e-6);
}

#[test]
fn test_project_point_to_plane() {
    let plane = Plane::xy();
    let point = XYZ::new(1.0, 2.0, 3.0);

    let projected = project_point_to_plane(point, &plane);

    assert!((projected.x - 1.0).abs() < 1e-6);
    assert!((projected.y - 2.0).abs() < 1e-6);
    assert!(projected.z.abs() < 1e-6);
}

#[test]
fn test_project_point_to_sphere() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let point = XYZ::new(2.0, 0.0, 0.0);

    let projected = project_point_to_sphere(point, &sphere);

    assert!((projected.x - 1.0).abs() < 1e-6);
    assert!(projected.y.abs() < 1e-6);
    assert!(projected.z.abs() < 1e-6);
}

#[test]
fn test_closest_points_segment_segment() {
    let seg1 = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let seg2 = Segment3::new(Point3::new(0.5, 1.0, 0.0), Point3::new(0.5, -1.0, 0.0));

    let (p1, p2) = closest_points_segment_segment(&seg1, &seg2);

    assert!((p1.x - 0.5).abs() < 1e-5);
    assert!(p1.y.abs() < 1e-5);
    assert!((p2.x - 0.5).abs() < 1e-5);
    assert!(p2.y.abs() < 1e-5);
}
