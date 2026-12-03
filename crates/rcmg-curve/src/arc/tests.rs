use super::*;
use approx::assert_relative_eq;

#[test]
fn test_circle_arc_creation() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );

    assert_eq!(arc.radius, 1.0);
    assert_eq!(arc.start_angle, 0.0);
}

#[test]
fn test_circle_arc_evaluate() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );

    let start = arc.evaluate(0.0);
    assert_relative_eq!(start.x, 1.0, epsilon = 1e-5);
    assert_relative_eq!(start.y, 0.0, epsilon = 1e-5);

    let end = arc.evaluate(1.0);
    assert_relative_eq!(end.x, -1.0, epsilon = 1e-5);
    assert_relative_eq!(end.y, 0.0, epsilon = 1e-5);
}

#[test]
fn test_circle_arc_curvature() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        2.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );

    let curvature = arc.curvature();
    assert_relative_eq!(curvature, 0.5, epsilon = 1e-5);
}

#[test]
fn test_circle_arc_length() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );

    let length = arc.arc_length();
    assert_relative_eq!(length, std::f32::consts::PI, epsilon = 1e-5);
}

#[test]
fn test_full_circle() {
    let circle = CircleArc::full_circle(XYZ::new(0.0, 0.0, 0.0), 1.0, XYZ::new(0.0, 0.0, 1.0));

    let length = circle.arc_length();
    assert_relative_eq!(length, 2.0 * std::f32::consts::PI, epsilon = 1e-5);
}

#[test]
fn test_ellipse_arc_creation() {
    let arc = EllipseArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        2.0,
        1.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );

    assert_eq!(arc.major_radius, 2.0);
    assert_eq!(arc.minor_radius, 1.0);
}

#[test]
fn test_ellipse_arc_evaluate() {
    let arc = EllipseArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        2.0,
        1.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );

    let start = arc.evaluate(0.0);
    assert_relative_eq!(start.x, 2.0, epsilon = 1e-5);
    assert_relative_eq!(start.y, 0.0, epsilon = 1e-5);

    let end = arc.evaluate(1.0);
    assert_relative_eq!(end.x, -2.0, epsilon = 1e-5);
    assert_relative_eq!(end.y, 0.0, epsilon = 1e-5);
}

#[test]
fn test_ellipse_eccentricity() {
    let arc = EllipseArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        2.0,
        1.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );

    let e = arc.eccentricity();
    let expected = (3.0_f32 / 4.0).sqrt();
    assert_relative_eq!(e, expected, epsilon = 1e-5);
}

#[test]
#[should_panic(expected = "半径必须大于 0")]
fn test_circle_arc_invalid_radius() {
    let _ = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        0.0,
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );
}

#[test]
#[should_panic(expected = "长轴半径必须大于等于短轴半径")]
fn test_ellipse_arc_invalid_radii() {
    let _ = EllipseArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        2.0, // 短轴大于长轴
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );
}

#[test]
fn test_circle_arc_zero_angle() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        0.0,
        0.0, // 零角度
        XYZ::new(0.0, 0.0, 1.0),
    );
    let length = arc.arc_length();
    assert_relative_eq!(length, 0.0, epsilon = 1e-5);
}

#[test]
fn test_circle_arc_full_rotation() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        0.0,
        2.0 * std::f32::consts::PI, // 完整圆
        XYZ::new(0.0, 0.0, 1.0),
    );
    let length = arc.arc_length();
    assert_relative_eq!(length, 2.0 * std::f32::consts::PI, epsilon = 1e-5);
}

#[test]
fn test_circle_arc_tangent_at_endpoints() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        0.0,
        std::f32::consts::PI / 2.0,
        XYZ::new(0.0, 0.0, 1.0),
    );
    let tangent_start = arc.tangent(0.0);
    let tangent_end = arc.tangent(1.0);
    // 切向量应该是单位向量
    assert_relative_eq!(tangent_start.length(), 1.0, epsilon = 1e-5);
    assert_relative_eq!(tangent_end.length(), 1.0, epsilon = 1e-5);
}

#[test]
fn test_ellipse_arc_degenerate_to_circle() {
    let arc = EllipseArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        1.0, // 长轴等于短轴，退化为圆
        0.0,
        std::f32::consts::PI,
        XYZ::new(0.0, 0.0, 1.0),
    );
    let e = arc.eccentricity();
    assert_relative_eq!(e, 0.0, epsilon = 1e-5); // 圆的离心率为 0
}

#[test]
fn test_ellipse_arc_zero_angle() {
    let arc = EllipseArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        2.0,
        1.0,
        0.0,
        0.0, // 零角度
        XYZ::new(0.0, 0.0, 1.0),
    );
    let start = arc.evaluate(0.0);
    let end = arc.evaluate(1.0);
    // 零角度时起点和终点应该相同
    assert_relative_eq!(start.x, end.x, epsilon = 1e-5);
    assert_relative_eq!(start.y, end.y, epsilon = 1e-5);
}

#[test]
fn test_circle_arc_negative_angle() {
    let arc = CircleArc::new(
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        std::f32::consts::PI,
        0.0, // 负角度（终点小于起点）
        XYZ::new(0.0, 0.0, 1.0),
    );
    let length = arc.arc_length();
    // 负角度应该取绝对值
    assert_relative_eq!(length, std::f32::consts::PI, epsilon = 1e-5);
}
