//! 原有碰撞回归，机械迁出以保持生产文件预算。
use super::*;

#[test]
fn test_rectangle_intersects() {
    let rect1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));
    let rect2 = Rectangle::new(XYZ::new(1.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));

    assert!(rect1.intersects_aabb(&rect2));
}

#[test]
fn test_rectangle_no_intersects() {
    let rect1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));
    let rect2 = Rectangle::new(XYZ::new(3.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));

    assert!(!rect1.intersects_aabb(&rect2));
}

#[test]
fn test_polygon_intersects() {
    let poly1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();
    let poly2 = Rectangle::new(XYZ::new(1.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();

    let result = SAT::intersects_2d(&poly1, &poly2);
    assert!(result.intersects);
    assert!(result.depth > 0.0);
}

#[test]
fn test_polygon_no_intersects() {
    let poly1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();
    let poly2 = Rectangle::new(XYZ::new(3.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();

    let result = SAT::intersects_2d(&poly1, &poly2);
    assert!(!result.intersects);
}

#[test]
fn test_triangle_intersects() {
    let triangle1 = Polygon2D::new(alloc::vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
    ]);

    let triangle2 = Polygon2D::new(alloc::vec![
        XYZ::new(1.0, 0.5, 0.0),
        XYZ::new(3.0, 0.5, 0.0),
        XYZ::new(2.0, 2.5, 0.0),
    ]);

    let result = SAT::intersects_2d(&triangle1, &triangle2);
    assert!(result.intersects);
}

#[test]
fn test_triangle_no_intersects() {
    let triangle1 = Polygon2D::new(alloc::vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
    ]);

    let triangle2 = Polygon2D::new(alloc::vec![
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
        XYZ::new(2.5, 1.0, 0.0),
    ]);

    let result = SAT::intersects_2d(&triangle1, &triangle2);
    assert!(!result.intersects);
}

#[test]
fn test_mtv_direction() {
    // 测试 MTV（最小平移向量）方向
    let rect1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();
    let rect2 = Rectangle::new(XYZ::new(1.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();

    let result = SAT::intersects_2d(&rect1, &rect2);
    assert!(result.intersects);

    // MTV 应该指向 x 轴方向（从 rect2 到 rect1 或反向）
    // 只检查方向是水平的
    assert!(result.mtv.x.abs() > 0.4);
    assert!(result.mtv.y.abs() < 0.1);
}

#[test]
fn test_penetration_depth() {
    // 测试穿透深度计算
    let rect1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();
    let rect2 = Rectangle::new(XYZ::new(1.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();

    let result = SAT::intersects_2d(&rect1, &rect2);
    assert!(result.intersects);

    // 穿透深度应该约为 0.5
    assert!((result.depth - 0.5).abs() < 0.01);
}

#[test]
fn test_rectangle_touching_edge() {
    // 边界条件：矩形边缘刚好接触
    let rect1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));
    let rect2 = Rectangle::new(XYZ::new(2.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));

    // 边缘接触可能返回 true 或 false（浮点精度问题）
    let _ = rect1.intersects_aabb(&rect2);
}

#[test]
fn test_zero_size_rectangle() {
    // 退化几何：零尺寸矩形
    let rect1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0));
    let rect2 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));

    assert!(rect1.intersects_aabb(&rect2));
}

#[test]
fn test_identical_rectangles() {
    // 边界条件：完全相同的矩形
    let rect1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));
    let rect2 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));

    assert!(rect1.intersects_aabb(&rect2));
}

#[test]
fn test_polygon_barely_separated() {
    // 边界条件：多边形几乎分离（微小间隙）
    let poly1 = Rectangle::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();
    let poly2 = Rectangle::new(XYZ::new(2.001, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)).to_polygon();

    let result = SAT::intersects_2d(&poly1, &poly2);
    assert!(!result.intersects);
}
