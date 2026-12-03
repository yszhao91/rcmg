use super::*;
use alloc::vec;

#[test]
fn test_bspline_creation() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let degree = 2;

    let bspline = BSpline::new(control_points, knots, degree);
    assert_eq!(bspline.degree(), 2);
    assert_eq!(bspline.control_points().len(), 3);
}

#[test]
fn test_uniform_bspline() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let bspline = BSpline::uniform(control_points, 2);
    assert_eq!(bspline.knots().len(), 6);
}

#[test]
fn test_open_uniform_bspline() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    ];
    let bspline = BSpline::open_uniform(control_points, 3);

    // 开放均匀 B 样条的首尾节点应该重复 p+1 次
    assert_eq!(bspline.knots()[0], 0.0);
    assert_eq!(bspline.knots()[1], 0.0);
    assert_eq!(bspline.knots()[2], 0.0);
    assert_eq!(bspline.knots()[3], 0.0);
}

#[test]
fn test_bspline_evaluate_endpoints() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
        XYZ::new(3.0, 3.0, 0.0),
        XYZ::new(4.0, 0.0, 0.0),
    ];
    let bspline = BSpline::open_uniform(control_points.clone(), 3);

    // 开放均匀 B 样条在端点处应该插值控制点
    let start = bspline.evaluate(0.0);
    let end = bspline.evaluate(1.0);

    assert!((start.x - control_points[0].x).abs() < 1e-5);
    assert!((start.y - control_points[0].y).abs() < 1e-5);
    assert!((end.x - control_points[3].x).abs() < 1e-5);
    assert!((end.y - control_points[3].y).abs() < 1e-5);
}

#[test]
fn test_bspline_evaluate_middle() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    ];
    let bspline = BSpline::open_uniform(control_points, 3);

    let point = bspline.evaluate(0.5);

    // 中点应该在合理范围内
    assert!(point.x >= 0.0 && point.x <= 3.0);
    assert!(point.y >= 0.0 && point.y <= 1.5);
}

#[test]
fn test_bspline_derivative() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    ];
    let bspline = BSpline::open_uniform(control_points, 3);

    let derivative = bspline.derivative(0.5, 1);

    // 导数应该是非零向量
    assert!(derivative.length() > 1e-5);
}

#[test]
fn test_find_span() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let bspline = BSpline::new(control_points, knots, 2);

    let span = bspline.find_span(0.5);
    assert!((2..3).contains(&span));
}

#[test]
fn test_basis_functions() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let bspline = BSpline::new(control_points, knots, 2);

    let span = bspline.find_span(0.5);
    let basis = bspline.basis_functions(span, 0.5);

    // 基函数之和应该等于 1
    let sum: f32 = basis.iter().sum();
    assert!((sum - 1.0).abs() < 1e-5);
}

#[test]
fn test_linear_bspline() {
    let control_points = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)];
    let knots = vec![0.0, 0.0, 1.0, 1.0];
    let bspline = BSpline::new(control_points, knots, 1);

    let point = bspline.evaluate(0.5);

    // 线性 B 样条应该是线性插值
    assert!((point.x - 0.5).abs() < 1e-5);
    assert!((point.y - 0.5).abs() < 1e-5);
}

#[test]
fn test_bspline_second_derivative() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let bspline = BSpline::open_uniform(control_points, 2);

    let d2 = bspline.derivative(0.5, 2);

    // 二阶导数应该是有限的
    assert!(d2.x.is_finite() && d2.y.is_finite());
}

#[test]
fn test_basis_functions_sum() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    ];
    let bspline = BSpline::open_uniform(control_points, 3);

    let span = bspline.find_span(0.5);
    let basis = bspline.basis_functions(span, 0.5);

    // 基函数之和应该等于 1
    let sum: f32 = basis.iter().sum();
    assert!((sum - 1.0).abs() < 1e-5);

    // 所有基函数应该非负
    for &b in &basis {
        assert!(b >= 0.0);
    }
}

#[test]
fn test_bspline_evaluate_at_knot() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let bspline = BSpline::open_uniform(control_points, 2);

    // 在节点处求值应该是有效的
    let point = bspline.evaluate(0.0);
    assert!(point.x.is_finite() && point.y.is_finite());
}

#[test]
fn test_find_span_boundary() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let bspline = BSpline::new(control_points, knots, 2);

    // 在边界处查找 span
    let span_start = bspline.find_span(0.0);
    let span_end = bspline.find_span(1.0);

    assert!(span_start >= 2);
    assert!(span_end >= 2);
}
