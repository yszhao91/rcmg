//! 有理曲线解析导数oracle，覆盖原生窄节点、统一权重缩放和低阶高阶商导数。
use rcmg_core::XYZ;
use rcmg_curve::{Curve, ParametricCurve};

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 2e-13 * expected.abs().max(f64::MIN_POSITIVE),
        "actual={actual:e}, expected={expected:e}"
    );
}

#[test]
fn degree_one_rational_has_nonzero_second_derivative() {
    for scale in [1e-200_f64, 1.0, 1e200] {
        let curve = ParametricCurve::<f64>::BSpline {
            degree: 1,
            control_points: vec![XYZ::ZERO, XYZ::new(2.0, 0.0, 0.0)],
            knots: vec![2.0, 2.0, 5.0, 5.0],
            weights: vec![scale, 3.0 * scale],
            closed: false,
        };
        assert!(curve.is_valid());
        assert_eq!(curve.domain(), (2.0, 5.0));
        let jet = curve.jet(3.5);
        close(curve.point_at(3.5).x, 1.5);
        close(jet.point.x, 1.5);
        close(jet.first.x, 0.5);
        close(jet.second.x, -1.0 / 3.0);
        close(Curve::derivative(&curve, 2.0).x, 2.0);
        close(Curve::derivative(&curve, 5.0).x, 2.0 / 9.0);
    }
}

#[test]
fn narrow_native_knots_and_closed_wrapping_are_not_epsilon_clipped() {
    let width = 1e-30_f64;
    let curve = ParametricCurve::<f64>::BSpline {
        degree: 1,
        control_points: vec![XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0)],
        knots: vec![0.0, 0.0, width, width],
        weights: vec![1.0, 1.0],
        closed: true,
    };
    assert!(curve.is_valid());
    close(curve.point_at(0.25 * width).x, 0.25);
    close(curve.point_at(1.25 * width).x, 0.25);
    close(curve.jet(0.25 * width).first.x, 1.0 / width);
    assert_eq!(curve.jet(0.25 * width).second, XYZ::ZERO);
    // 显式映射保原生节点/权重及closed元数据，不以第二数据模型表达另一精度。
    let widened = curve.map_scalar(|v| *v).map_scalar(|v| *v);
    assert_eq!(widened, curve);
    let data = curve.map_scalar(|v| v.to_string());
    match data {
        ParametricCurve::BSpline {
            degree,
            knots,
            weights,
            closed,
            ..
        } => {
            assert_eq!(degree, 1);
            assert!(closed);
            assert_eq!(knots[2], width.to_string());
            assert_eq!(weights, ["1", "1"]);
        }
        _ => panic!("映射不能更改表示"),
    }
}

#[test]
fn rational_quadratic_jet_uses_quotient_rule_at_stationary_denominator() {
    let curve = ParametricCurve::<f64>::RationalQuadratic {
        start: XYZ::ZERO,
        control: XYZ::new(1.0, 0.0, 0.0),
        end: XYZ::new(3.0, 0.0, 0.0),
        weight: 2.0,
    };
    assert!(curve.is_valid());
    let jet = curve.jet(0.5);
    close(jet.point.x, 7.0 / 6.0);
    close(jet.first.x, 2.0);
    close(jet.second.x, 16.0 / 9.0);
    close(curve.jet(0.0).first.x, 4.0);
    close(curve.jet(1.0).first.x, 8.0);
}

#[test]
fn world_translation_does_not_cancel_rational_derivatives() {
    for origin in [0.0_f64, 16_777_216.0, 1_073_741_824.0] {
        let curve = ParametricCurve::<f64>::RationalQuadratic {
            start: XYZ::new(origin, 0.0, 0.0),
            control: XYZ::new(origin + 0.125, 0.25, 0.0),
            end: XYZ::new(origin + 0.25, 0.0, 0.0),
            weight: 2.0,
        };
        let jet = curve.jet(0.5);
        assert_eq!(jet.point.x, origin + 0.125);
        close(jet.first.x, 1.0 / 6.0);
        close(jet.second.y, -8.0 / 9.0);
        assert_eq!(jet.first.y, 0.0);
        assert_eq!(jet.second.x, 0.0);
    }
}

#[test]
fn valid_negative_middle_weight_is_not_clamped_to_f32_floor() {
    let weight = -1.0 + 1e-10;
    let curve = ParametricCurve::<f64>::RationalQuadratic {
        start: XYZ::ZERO,
        control: XYZ::new(0.0, 1.0, 0.0),
        end: XYZ::ZERO,
        weight,
    };
    assert!(curve.is_valid());
    let expected = weight / (1.0 + weight);
    close(curve.point_at(0.5).y, expected);
    close(curve.jet(0.5).point.y, expected);
    assert_eq!(curve.jet(0.5).first, XYZ::ZERO);
}
