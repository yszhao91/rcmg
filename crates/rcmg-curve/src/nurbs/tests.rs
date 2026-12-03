use super::*;
use approx::assert_relative_eq;

#[test]
fn test_nurbs_creation() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
        XYZ::new(3.0, 3.0, 0.0),
        XYZ::new(4.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 2.0, 1.0, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let degree = 3;

    let nurbs = NurbsCurve::new(control_points, weights, knots, degree);
    assert_eq!(nurbs.degree(), 3);
    assert_eq!(nurbs.control_points().len(), 4);
}

#[test]
fn test_nurbs_uniform() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let degree = 2;

    let nurbs = NurbsCurve::uniform(control_points, knots, degree);
    assert_eq!(nurbs.weights().len(), 3);
    assert_eq!(nurbs.weights()[0], 1.0);
}

#[test]
fn test_nurbs_evaluate_endpoints() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
        XYZ::new(3.0, 3.0, 0.0),
        XYZ::new(4.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 1.0, 1.0, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let degree = 3;

    let nurbs = NurbsCurve::new(control_points.clone(), weights, knots, degree);

    // 起点应该等于第一个控制点
    let start = nurbs.evaluate(0.0);
    assert_relative_eq!(start.x, control_points[0].x, epsilon = 1e-5);
    assert_relative_eq!(start.y, control_points[0].y, epsilon = 1e-5);

    // 终点应该等于最后一个控制点
    let end = nurbs.evaluate(1.0);
    assert_relative_eq!(end.x, control_points[3].x, epsilon = 1e-5);
    assert_relative_eq!(end.y, control_points[3].y, epsilon = 1e-5);
}

#[test]
fn test_nurbs_parameter_range() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 1.0, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let degree = 2;

    let nurbs = NurbsCurve::new(control_points, weights, knots, degree);
    let (t_min, t_max) = nurbs.parameter_range();
    assert_eq!(t_min, 0.0);
    assert_eq!(t_max, 1.0);
}

#[test]
fn test_nurbs_tangent() {
    let control_points = vec![
        XYZ::new(0.0_f32, 0.0_f32, 0.0_f32),
        XYZ::new(1.0_f32, 0.0_f32, 0.0_f32),
        XYZ::new(2.0_f32, 0.0_f32, 0.0_f32),
    ];
    let weights = vec![1.0_f32, 1.0_f32, 1.0_f32];
    let knots = vec![0.0_f32, 0.0_f32, 0.0_f32, 1.0_f32, 1.0_f32, 1.0_f32];
    let degree = 2;

    let nurbs = NurbsCurve::new(control_points, weights, knots, degree);
    let tangent = nurbs.tangent(0.5);

    // 对于直线，切向量应该沿 X 轴
    assert_relative_eq!(tangent.x.abs(), 1.0_f32, epsilon = 1e-2);
    assert_relative_eq!(tangent.y.abs(), 0.0_f32, epsilon = 1e-2);
}

#[test]
#[should_panic(expected = "权重数量必须等于控制点数量")]
fn test_nurbs_invalid_weights() {
    let control_points = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)];
    let weights = vec![1.0]; // 错误：权重数量不匹配
    let knots = vec![0.0, 0.0, 1.0, 1.0];
    let degree = 1;

    let _ = NurbsCurve::new(control_points, weights, knots, degree);
}

#[test]
fn test_nurbs_evaluate_midpoint() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 1.0, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let degree = 2;

    let nurbs = NurbsCurve::new(control_points, weights, knots, degree);
    let mid = nurbs.evaluate(0.5);

    // 中点应该在曲线上
    assert!(mid.x >= 0.0 && mid.x <= 2.0);
}

#[test]
fn test_nurbs_derivative_order() {
    let control_points = vec![
        XYZ::new(0.0_f32, 0.0, 0.0),
        XYZ::new(1.0_f32, 1.0, 0.0),
        XYZ::new(2.0_f32, 0.0, 0.0),
    ];
    let weights = vec![1.0_f32, 1.0, 1.0];
    let knots = vec![0.0_f32, 0.0, 0.0, 1.0, 1.0, 1.0];
    let degree = 2;

    let nurbs = NurbsCurve::new(control_points, weights, knots, degree);
    let d1 = nurbs.derivative(0.5, 1);
    let d2 = nurbs.derivative(0.5, 2);

    // 导数应该是有限的
    assert!(d1.x.is_finite() && d1.y.is_finite());
    assert!(d2.x.is_finite() && d2.y.is_finite());
}

#[test]
fn test_nurbs_derivative_preserves_endpoint_one_sided_limits() {
    let nurbs = NurbsCurve::new(
        vec![
            XYZ::new(0.0_f32, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
        vec![1.0_f32, 1.0, 1.0],
        vec![0.0_f32, 0.0, 0.0, 1.0, 1.0, 1.0],
        2,
    );

    assert_relative_eq!(nurbs.derivative(0.0, 1).x, 2.0, epsilon = 1.0e-5);
    assert_relative_eq!(nurbs.derivative(0.0, 1).y, 2.0, epsilon = 1.0e-5);
    assert_relative_eq!(nurbs.derivative(1.0, 1).x, 2.0, epsilon = 1.0e-5);
    assert_relative_eq!(nurbs.derivative(1.0, 1).y, -2.0, epsilon = 1.0e-5);
    assert_relative_eq!(nurbs.derivative(1.0, 2).x, 0.0, epsilon = 1.0e-5);
    assert_relative_eq!(nurbs.derivative(1.0, 2).y, -4.0, epsilon = 1.0e-5);
}

#[test]
fn test_nurbs_regular_tangent_uses_endpoint_higher_order_jet() {
    let nurbs = NurbsCurve::new(
        vec![
            XYZ::new(0.0_f32, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
        vec![1.0_f32; 4],
        vec![0.0_f32, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
    );

    assert_relative_eq!(nurbs.derivative(1.0, 1).length(), 0.0, epsilon = 1.0e-6);
    assert!(nurbs.regular_tangent_derivative(1.0).x > 0.0);
}

#[test]
fn test_nurbs_curvature() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 1.0, 1.0];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let degree = 2;

    let nurbs = NurbsCurve::new(control_points, weights, knots, degree);
    let k = nurbs.curvature(0.5);

    // 曲率应该是非负的
    assert!(k >= 0.0);
}

#[test]
fn test_nurbs_uniform_weights() {
    let control_points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let degree = 2;

    let nurbs = NurbsCurve::uniform(control_points, knots, degree);

    // 所有权重应该为 1
    for &w in nurbs.weights() {
        assert_eq!(w, 1.0);
    }
}
