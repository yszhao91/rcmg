//! 原 Polygon2 测试逐字职责迁移。
use super::*;

#[test]
fn test_polygon_creation() {
    let vertices = vec![
        XY::new(0.0, 0.0),
        XY::new(1.0, 0.0),
        XY::new(1.0, 1.0),
        XY::new(0.0, 1.0),
    ];
    let polygon = Polygon2::new(vertices.clone());
    assert_eq!(polygon.vertices, vertices);
}

#[test]
fn test_rectangle() {
    let rect = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(2.0, 3.0));
    assert_eq!(rect.vertex_count(), 4);
    assert!((rect.area() - 6.0).abs() < 1e-5);
}

#[test]
fn test_regular_polygon() {
    let hexagon = Polygon2::regular(XY::ZERO, 1.0, 6);
    assert_eq!(hexagon.vertex_count(), 6);
}

#[test]
fn test_area() {
    let square = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(2.0, 2.0));
    assert!((square.area() - 4.0).abs() < 1e-5);
}

#[test]
fn test_perimeter() {
    let square = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(2.0, 2.0));
    assert!((square.perimeter() - 8.0).abs() < 1e-5);
}

#[test]
fn test_centroid() {
    let square = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(2.0, 2.0));
    let centroid = square.centroid();
    assert!((centroid.x - 1.0).abs() < 1e-5);
    assert!((centroid.y - 1.0).abs() < 1e-5);
}

#[test]
fn test_contains() {
    let square = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(2.0, 2.0));
    assert!(square.contains(XY::new(1.0, 1.0)));
    assert!(!square.contains(XY::new(3.0, 3.0)));
    assert!(!square.contains(XY::new(-1.0, 1.0)));
}

#[test]
fn test_is_convex() {
    let square = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(2.0, 2.0));
    assert!(square.is_convex());

    // 凹多边形
    let concave = Polygon2::new(vec![
        XY::new(0.0, 0.0),
        XY::new(2.0, 0.0),
        XY::new(2.0, 2.0),
        XY::new(1.0, 1.0), // 凹点
        XY::new(0.0, 2.0),
    ]);
    assert!(!concave.is_convex());
}

#[test]
fn test_bounding_box() {
    let polygon = Polygon2::new(vec![
        XY::new(1.0, 2.0),
        XY::new(3.0, 1.0),
        XY::new(4.0, 3.0),
        XY::new(2.0, 4.0),
    ]);
    let (min, max) = polygon.bounding_box();
    assert_eq!(min, XY::new(1.0, 1.0));
    assert_eq!(max, XY::new(4.0, 4.0));
}

#[test]
fn test_translate() {
    let square = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(1.0, 1.0));
    let translated = square.translate(XY::new(2.0, 3.0));
    let centroid = translated.centroid();
    assert!((centroid.x - 2.5).abs() < 1e-5);
    assert!((centroid.y - 3.5).abs() < 1e-5);
}

#[test]
fn test_scale() {
    let square = Polygon2::rectangle(XY::new(0.0, 0.0), XY::new(1.0, 1.0));
    let scaled = square.scale(2.0);
    assert!((scaled.area() - 4.0).abs() < 1e-5);
}

#[test]
fn test_rotate() {
    let square = Polygon2::rectangle(XY::new(-1.0, -1.0), XY::new(1.0, 1.0));
    let rotated = square.rotate(core::f32::consts::FRAC_PI_2);
    // 旋转 90 度后面积应该不变
    assert!((rotated.area() - 4.0).abs() < 1e-4);
}
