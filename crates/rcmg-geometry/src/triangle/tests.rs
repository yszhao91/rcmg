use super::*;

#[test]
fn test_triangle2_creation() {
    let tri = Triangle2::new(
        Point2::new(0.0, 0.0),
        Point2::new(4.0, 0.0),
        Point2::new(2.0, 3.0),
    );
    assert_eq!(tri.a, Point2::new(0.0, 0.0));
    assert_eq!(tri.b, Point2::new(4.0, 0.0));
    assert_eq!(tri.c, Point2::new(2.0, 3.0));
}

#[test]
fn test_triangle2_area() {
    let tri = Triangle2::new(
        Point2::new(0.0, 0.0),
        Point2::new(4.0, 0.0),
        Point2::new(2.0, 3.0),
    );
    assert_eq!(tri.area(), 6.0);
}

#[test]
fn test_triangle2_centroid() {
    let tri = Triangle2::new(
        Point2::new(0.0, 0.0),
        Point2::new(3.0, 0.0),
        Point2::new(0.0, 3.0),
    );
    let centroid = tri.centroid();
    assert!((centroid.x() - 1.0).abs() < 1e-6);
    assert!((centroid.y() - 1.0).abs() < 1e-6);
}

#[test]
fn test_triangle2_contains_point() {
    let tri = Triangle2::new(
        Point2::new(0.0, 0.0),
        Point2::new(4.0, 0.0),
        Point2::new(2.0, 3.0),
    );

    // 点在三角形内
    assert!(tri.contains_point(&Point2::new(2.0, 1.0)));

    // 点在三角形外
    assert!(!tri.contains_point(&Point2::new(5.0, 5.0)));

    // 顶点
    assert!(tri.contains_point(&Point2::new(0.0, 0.0)));
}

#[test]
fn test_triangle2_barycentric() {
    let tri = Triangle2::new(
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.0, 1.0),
    );

    let p = Point2::new(0.25, 0.25);
    let (u, v, w) = tri.barycentric(&p);

    // 验证重心坐标和为 1
    assert!((u + v + w - 1.0).abs() < 1e-6);

    // 验证重心坐标重建点
    let reconstructed = Point2::new(
        u * tri.a.x() + v * tri.b.x() + w * tri.c.x(),
        u * tri.a.y() + v * tri.b.y() + w * tri.c.y(),
    );
    assert!((reconstructed.x() - p.x()).abs() < 1e-6);
    assert!((reconstructed.y() - p.y()).abs() < 1e-6);
}

#[test]
fn test_triangle2_perimeter() {
    let tri = Triangle2::new(
        Point2::new(0.0, 0.0),
        Point2::new(3.0, 0.0),
        Point2::new(0.0, 4.0),
    );
    assert_eq!(tri.perimeter(), 12.0);
}

#[test]
fn test_triangle3_creation() {
    let tri = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 0.0),
        Point3::new(2.0, 3.0, 0.0),
    );
    assert_eq!(tri.a, Point3::new(0.0, 0.0, 0.0));
    assert_eq!(tri.b, Point3::new(4.0, 0.0, 0.0));
    assert_eq!(tri.c, Point3::new(2.0, 3.0, 0.0));
}

#[test]
fn test_triangle3_area() {
    let tri = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 0.0),
        Point3::new(2.0, 3.0, 0.0),
    );
    assert_eq!(tri.area(), 6.0);
}

#[test]
fn test_triangle3_normal() {
    let tri = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
    );
    let normal = tri.normal();

    // 法向量应该指向 Z 轴正方向
    assert!((normal.x() - 0.0).abs() < 1e-6);
    assert!((normal.y() - 0.0).abs() < 1e-6);
    assert!((normal.z() - 1.0).abs() < 1e-6);
}

#[test]
fn test_triangle3_centroid() {
    let tri = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(3.0, 0.0, 0.0),
        Point3::new(0.0, 3.0, 0.0),
    );
    let centroid = tri.centroid();
    assert!((centroid.x() - 1.0).abs() < 1e-6);
    assert!((centroid.y() - 1.0).abs() < 1e-6);
    assert!((centroid.z() - 0.0).abs() < 1e-6);
}

#[test]
fn test_triangle3_perimeter() {
    let tri = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(3.0, 0.0, 0.0),
        Point3::new(0.0, 4.0, 0.0),
    );
    assert_eq!(tri.perimeter(), 12.0);
}

#[test]
fn test_triangle3_distance_to_point() {
    let tri = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(4.0, 0.0, 0.0),
        Point3::new(2.0, 3.0, 0.0),
    );

    // 点在三角形平面上方
    let p = Point3::new(2.0, 1.0, 5.0);
    assert!((tri.distance_to_point(&p) - 5.0).abs() < 1e-5);
}
