//! 原生f64数据/公共Curve消费者；解析oracle覆盖坐标、尺度和参数域。
use rcmg_core::XYZ;
use rcmg_curve::{Curve, CurveControl, ParametricCurve, sample_curve};

fn close(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs().max(f64::MIN_POSITIVE),
        "actual={actual:e}, expected={expected:e}"
    );
}

#[test]
fn large_world_keeps_small_features_without_f32_roundtrip() {
    let origin = 16_777_216.0_f64;
    let curve = ParametricCurve::<f64>::Line {
        start: XYZ::new(origin, -origin, 3.0),
        end: XYZ::new(origin + 0.125, -origin + 0.25, 3.0),
    };
    assert!(curve.is_valid());
    let generic: &dyn Curve<f64> = &curve;
    assert_eq!(
        generic.evaluate(0.5),
        XYZ::new(origin + 0.0625, -origin + 0.125, 3.0)
    );
    assert_eq!(generic.derivative(0.5), XYZ::new(0.125, 0.25, 0.0));
    assert_eq!(
        sample_curve(generic, 3)[2],
        curve.control_point(CurveControl::End).unwrap()
    );
    close(curve.length().unwrap(), 0.125 * 5.0_f64.sqrt(), 3e-15);
}

#[test]
fn tiny_and_large_circles_preserve_radius_and_native_angle() {
    for radius in [1e-200_f64, 1e-12, 1.0, 1e200] {
        let curve = ParametricCurve::<f64>::Circle {
            center: XYZ::ZERO,
            rim: XYZ::new(radius, 0.0, 0.0),
            normal: XYZ::new(0.0, 0.0, 1e-200),
        };
        assert!(curve.is_valid());
        assert_eq!(curve.domain(), (0.0, core::f64::consts::TAU));
        let jet = curve.jet(core::f64::consts::FRAC_PI_2);
        close(jet.point.y, radius, 3e-15);
        close(jet.first.x, -radius, 3e-15);
        close(jet.second.y, -radius, 3e-15);
        close(Curve::tangent(&curve, 0.0).y, 1.0, 3e-15);
        close(
            curve.length().unwrap(),
            core::f64::consts::TAU * radius,
            4e-15,
        );
    }
}

#[test]
fn arc_direction_survives_radius_squared_underflow_and_overflow() {
    for radius in [1e-200_f64, 1e200] {
        for clockwise in [false, true] {
            let curve = ParametricCurve::<f64>::CircularArc {
                center: XYZ::ZERO,
                start: XYZ::new(radius, 0.0, 0.0),
                end: XYZ::new(0.0, radius, 0.0),
                normal: XYZ::new(0.0, 0.0, 1.0),
                clockwise,
            };
            assert!(curve.is_valid());
            let angle = if clockwise {
                -3.0 * core::f64::consts::FRAC_PI_4
            } else {
                core::f64::consts::FRAC_PI_4
            };
            let jet = curve.jet(0.5);
            close(jet.point.x, radius * angle.cos(), 3e-15);
            close(jet.point.y, radius * angle.sin(), 3e-15);
            assert_eq!(curve.point_at(0.0), XYZ::new(radius, 0.0, 0.0));
            assert_eq!(curve.point_at(1.0), XYZ::new(0.0, radius, 0.0));
        }
    }
}

#[test]
fn projection_is_invariant_under_world_scale_without_fixed_meter_threshold() {
    for scale in [1e-200_f64, 1e-12, 1.0, 1e200] {
        let curve = ParametricCurve::<f64>::Line {
            start: XYZ::ZERO,
            end: XYZ::new(3.0 * scale, 0.0, 0.0),
        };
        close(
            curve.nearest_parameter(XYZ::new(scale, scale, 0.0)),
            1.0 / 3.0,
            3e-15,
        );
    }
}

#[test]
fn remaining_analytic_families_keep_native_f64_domains_and_derivatives() {
    let parabola = ParametricCurve::<f64>::Parabola {
        vertex: XYZ::new(1.0, 2.0, 3.0),
        axis: XYZ::new(0.0, 1.0, 0.0),
        lateral: XYZ::new(2.0, 0.0, 0.0),
        min_parameter: 2.0,
        max_parameter: 4.0,
    };
    assert!(parabola.is_valid());
    assert_eq!(parabola.jet(3.0).first, XYZ::new(2.0, 6.0, 0.0));
    let hyperbola = ParametricCurve::<f64>::Hyperbola {
        center: XYZ::ZERO,
        major: XYZ::new(2.0, 0.0, 0.0),
        minor: XYZ::new(0.0, 3.0, 0.0),
        branch: -1,
        min_parameter: -2.0,
        max_parameter: 2.0,
    };
    assert!(hyperbola.is_valid());
    close(hyperbola.jet(0.7).first.x, -2.0 * 0.7_f64.sinh(), 2e-15);
    close(hyperbola.jet(0.7).second.y, 3.0 * 0.7_f64.sinh(), 2e-15);
    let ellipse = ParametricCurve::<f64>::Ellipse {
        center: XYZ::ZERO,
        major: XYZ::new(2.0, 0.0, 0.0),
        minor: XYZ::new(0.0, 3.0, 0.0),
    };
    assert!(ellipse.is_valid());
    close(ellipse.point_at(0.7).y, 3.0 * 0.7_f64.sin(), 2e-15);
    let arc = ParametricCurve::<f64>::EllipticArc {
        center: XYZ::ZERO,
        major: XYZ::new(2.0, 0.0, 0.0),
        minor: XYZ::new(0.0, 3.0, 0.0),
        start_angle: 0.1,
        end_angle: 1.3,
        clockwise: false,
    };
    assert!(arc.is_valid());
    close(arc.jet(0.5).first.y, 3.6 * 0.7_f64.cos(), 3e-15);
    let bezier = ParametricCurve::<f64>::Bezier {
        control_points: vec![XYZ::ZERO, XYZ::new(1.0, 2.0, 0.0), XYZ::new(2.0, 0.0, 0.0)],
    };
    assert!(bezier.is_valid());
    assert_eq!(bezier.jet(0.5).point, XYZ::new(1.0, 1.0, 0.0));
    assert_eq!(bezier.jet(0.5).second, XYZ::new(0.0, -8.0, 0.0));
    let (lo, hi) = Curve::conservative_bounds(&bezier, (0.25, 0.75)).unwrap();
    assert!(lo.y <= 0.75 && hi.y >= 1.0);
}
