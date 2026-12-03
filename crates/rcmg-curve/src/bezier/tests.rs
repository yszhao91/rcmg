use super::*;

#[test]
fn test_quadratic_bezier_endpoints() {
    let curve = QuadraticBezier::new(XYZ::ZERO, XYZ::new(1.0, 1.0, 0.0), XYZ::new(2.0, 0.0, 0.0));

    assert_eq!(curve.evaluate(0.0), curve.p0);
    assert_eq!(curve.evaluate(1.0), curve.p2);
}

#[test]
fn test_quadratic_bezier_midpoint() {
    let curve = QuadraticBezier::new(XYZ::ZERO, XYZ::new(1.0, 1.0, 0.0), XYZ::new(2.0, 0.0, 0.0));

    let mid = curve.evaluate(0.5);
    assert!((mid.x - 1.0).abs() < 1e-5);
    assert!((mid.y - 0.5).abs() < 1e-5);
}

#[test]
fn test_quadratic_bezier_split() {
    let curve = QuadraticBezier::new(XYZ::ZERO, XYZ::new(1.0, 1.0, 0.0), XYZ::new(2.0, 0.0, 0.0));

    let (left, right) = curve.split(0.5);

    assert_eq!(left.p0, curve.p0);
    assert_eq!(right.p2, curve.p2);
    assert_eq!(left.p2, right.p0);
}

#[test]
fn test_cubic_bezier_endpoints() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    assert_eq!(curve.evaluate(0.0), curve.p0);
    assert_eq!(curve.evaluate(1.0), curve.p3);
}

#[test]
fn test_cubic_bezier_midpoint() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let mid = curve.evaluate(0.5);
    assert!((mid.x - 1.5).abs() < 1e-5);
}

#[test]
fn test_cubic_bezier_split() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let (left, right) = curve.split(0.5);

    assert_eq!(left.p0, curve.p0);
    assert_eq!(right.p3, curve.p3);
    assert_eq!(left.p3, right.p0);
}

#[test]
fn test_cubic_bezier_arc_length() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let length = curve.arc_length(100);
    assert!((length - 3.0).abs() < 0.1); // 直线长度应该接近 3.0
}

#[test]
fn test_quadratic_bezier_derivative() {
    let curve = QuadraticBezier::new(XYZ::ZERO, XYZ::new(1.0, 1.0, 0.0), XYZ::new(2.0, 0.0, 0.0));

    let deriv = curve.derivative(0.5);
    // 导数应该是有限的
    assert!(deriv.x.is_finite() && deriv.y.is_finite());
}

#[test]
fn test_cubic_bezier_derivative() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let deriv = curve.derivative(0.5);
    // 导数应该是有限的
    assert!(deriv.x.is_finite() && deriv.y.is_finite());
}

#[test]
fn test_quadratic_bezier_split_at_zero() {
    let curve = QuadraticBezier::new(XYZ::ZERO, XYZ::new(1.0, 1.0, 0.0), XYZ::new(2.0, 0.0, 0.0));

    let (left, right) = curve.split(0.0);
    // t=0 时，左侧退化为点
    assert_eq!(left.p0, curve.p0);
    assert_eq!(right.p2, curve.p2);
}

#[test]
fn test_cubic_bezier_split_at_one() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let (left, right) = curve.split(1.0);
    // t=1 时，右侧退化为点
    assert_eq!(left.p0, curve.p0);
    assert_eq!(right.p3, curve.p3);
}

#[test]
fn test_quadratic_bezier_evaluate_clamping() {
    let curve = QuadraticBezier::new(XYZ::ZERO, XYZ::new(1.0, 1.0, 0.0), XYZ::new(2.0, 0.0, 0.0));

    // t < 0 应该被钳制到 0
    assert_eq!(curve.evaluate(-0.5), curve.p0);
    // t > 1 应该被钳制到 1
    assert_eq!(curve.evaluate(1.5), curve.p2);
}

#[test]
fn test_cubic_bezier_evaluate_clamping() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    // t < 0 应该被钳制到 0
    assert_eq!(curve.evaluate(-0.5), curve.p0);
    // t > 1 应该被钳制到 1
    assert_eq!(curve.evaluate(1.5), curve.p3);
}
