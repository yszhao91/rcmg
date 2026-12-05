use super::*;

#[test]
fn test_point2_creation() {
    let p = Point2::new(1.0, 2.0);
    assert_eq!(p.x(), 1.0);
    assert_eq!(p.y(), 2.0);
}

#[test]
fn test_point2_origin() {
    let p = Point2::<f32>::origin();
    assert_eq!(p.x(), 0.0);
    assert_eq!(p.y(), 0.0);
}

#[test]
fn test_point2_operators() {
    let p1 = Point2::new(1.0, 2.0);
    let p2 = Point2::new(4.0, 6.0);

    // Point2 - Point2 → Vec2
    let v: Vec2<f32> = p2 - p1;
    assert_eq!(v.x(), 3.0);
    assert_eq!(v.y(), 4.0);

    // Point2 + Vec2 → Point2
    let p3 = p1 + v;
    assert_eq!(p3.x(), 4.0);
    assert_eq!(p3.y(), 6.0);

    // Point2 - Vec2 → Point2
    let p4 = p2 - v;
    assert_eq!(p4.x(), 1.0);
    assert_eq!(p4.y(), 2.0);
}

#[test]
fn test_point2_distance() {
    let p1 = Point2::new(0.0, 0.0);
    let p2 = Point2::new(3.0, 4.0);
    assert_eq!(p1.distance(&p2), 5.0);
    assert_eq!(p1.distance_squared(&p2), 25.0);
}

#[test]
fn test_point2_midpoint() {
    let p1 = Point2::new(0.0, 0.0);
    let p2 = Point2::new(4.0, 6.0);
    let mid = p1.midpoint(&p2);
    assert_eq!(mid.x(), 2.0);
    assert_eq!(mid.y(), 3.0);
}

#[test]
fn test_point3_creation() {
    let p = Point3::new(1.0, 2.0, 3.0);
    assert_eq!(p.x(), 1.0);
    assert_eq!(p.y(), 2.0);
    assert_eq!(p.z(), 3.0);
}

#[test]
fn test_point3_origin() {
    let p = Point3::<f32>::origin();
    assert_eq!(p.x(), 0.0);
    assert_eq!(p.y(), 0.0);
    assert_eq!(p.z(), 0.0);
}

#[test]
fn test_point3_operators() {
    let p1 = Point3::new(1.0, 2.0, 3.0);
    let p2 = Point3::new(4.0, 6.0, 9.0);

    // Point3 - Point3 → Vec3
    let v: Vec3<f32> = p2 - p1;
    assert_eq!(v.x(), 3.0);
    assert_eq!(v.y(), 4.0);
    assert_eq!(v.z(), 6.0);

    // Point3 + Vec3 → Point3
    let p3 = p1 + v;
    assert_eq!(p3.x(), 4.0);
    assert_eq!(p3.y(), 6.0);
    assert_eq!(p3.z(), 9.0);

    // Point3 - Vec3 → Point3
    let p4 = p2 - v;
    assert_eq!(p4.x(), 1.0);
    assert_eq!(p4.y(), 2.0);
    assert_eq!(p4.z(), 3.0);
}

#[test]
fn test_point3_distance() {
    let p1 = Point3::new(0.0, 0.0, 0.0);
    let p2 = Point3::new(3.0, 4.0, 0.0);
    assert_eq!(p1.distance(&p2), 5.0);
    assert_eq!(p1.distance_squared(&p2), 25.0);
}

#[test]
fn test_point3_midpoint() {
    let p1 = Point3::new(0.0, 0.0, 0.0);
    let p2 = Point3::new(4.0, 6.0, 8.0);
    let mid = p1.midpoint(&p2);
    assert_eq!(mid.x(), 2.0);
    assert_eq!(mid.y(), 3.0);
    assert_eq!(mid.z(), 4.0);
}

#[test]
fn test_point3_barycentric() {
    let p1 = Point3::new(0.0, 0.0, 0.0);
    let p2 = Point3::new(1.0, 0.0, 0.0);
    let p3 = Point3::new(0.0, 1.0, 0.0);
    let p = Point3::new(0.25, 0.25, 0.0);

    let (u, v, w) = Point3::barycentric(&p1, &p2, &p3, &p);

    // 验证重心坐标和为 1
    assert!((u + v + w - 1.0).abs() < 1e-6);

    // 验证重心坐标重建点
    let reconstructed = Point3::new(
        u * p1.x() + v * p2.x() + w * p3.x(),
        u * p1.y() + v * p2.y() + w * p3.y(),
        u * p1.z() + v * p2.z() + w * p3.z(),
    );
    assert!((reconstructed.x() - p.x()).abs() < 1e-6);
    assert!((reconstructed.y() - p.y()).abs() < 1e-6);
    assert!((reconstructed.z() - p.z()).abs() < 1e-6);
}

#[test]
fn test_point2_distance_to_self() {
    let p = Point2::new(1.0, 2.0);
    assert_eq!(p.distance(&p), 0.0);
    assert_eq!(p.distance_squared(&p), 0.0);
}

#[test]
fn test_point3_distance_to_self() {
    let p = Point3::new(1.0, 2.0, 3.0);
    assert_eq!(p.distance(&p), 0.0);
    assert_eq!(p.distance_squared(&p), 0.0);
}

#[test]
fn test_point2_lerp_endpoints() {
    let p1 = Point2::new(0.0, 0.0);
    let p2 = Point2::new(4.0, 6.0);
    assert_eq!(p1.lerp(&p2, 0.0), p1);
    assert_eq!(p1.lerp(&p2, 1.0), p2);
}

#[test]
fn test_point3_lerp_endpoints() {
    let p1 = Point3::new(0.0, 0.0, 0.0);
    let p2 = Point3::new(4.0, 6.0, 8.0);
    assert_eq!(p1.lerp(&p2, 0.0), p1);
    assert_eq!(p1.lerp(&p2, 1.0), p2);
}

#[test]
fn test_point2_midpoint_same_point() {
    let p = Point2::new(1.0, 2.0);
    let mid = p.midpoint(&p);
    assert_eq!(mid, p);
}

#[test]
fn test_point3_midpoint_same_point() {
    let p = Point3::new(1.0, 2.0, 3.0);
    let mid = p.midpoint(&p);
    assert_eq!(mid, p);
}
