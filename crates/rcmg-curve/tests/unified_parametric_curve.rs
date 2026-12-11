//! 统一Curve的实际算子消费者；解析oracle不依赖被测原生求值器。
use rcmg_core::XYZ;
use rcmg_curve::{Curve, ParametricCurve, curve_length, sample_curve};

fn sample_generic<C: Curve<f32>>(curve: &C, parameter: f32) -> (XYZ<f32>, XYZ<f32>) {
    (curve.evaluate(parameter), curve.derivative(parameter))
}

#[test]
fn line_uses_same_generic_sampling_and_length_ports() {
    let curve = ParametricCurve::Line {
        start: XYZ::new(1.0, -2.0, 3.0),
        end: XYZ::new(4.0, 2.0, 3.0),
    };
    assert!(curve.is_valid());
    let (point, derivative) = sample_generic(&curve, 0.5);
    assert_eq!(point, XYZ::new(2.5, 0.0, 3.0));
    assert_eq!(derivative, XYZ::new(3.0, 4.0, 0.0));
    assert_eq!(Curve::tangent(&curve, 0.5), XYZ::new(0.6, 0.8, 0.0));
    assert_eq!(sample_curve(&curve, 3)[1], point);
    assert!((curve_length(&curve, 0.0, 1.0, 1e-5).unwrap() - 5.0).abs() < 1e-5);
}

#[test]
fn non_unit_native_domain_is_not_silently_renormalized() {
    let curve = ParametricCurve::Parabola {
        vertex: XYZ::new(1.0, 2.0, 3.0),
        axis: XYZ::new(0.0, 1.0, 0.0),
        lateral: XYZ::new(2.0, 0.0, 0.0),
        min_parameter: 2.0,
        max_parameter: 4.0,
    };
    assert!(curve.is_valid());
    assert_eq!(Curve::parameter_range(&curve), (2.0, 4.0));
    let (point, derivative) = sample_generic(&curve, 3.0);
    assert_eq!(point, XYZ::new(7.0, 11.0, 3.0));
    assert_eq!(derivative, XYZ::new(2.0, 6.0, 0.0));
    let samples = sample_curve(&curve, 3);
    assert_eq!(samples[0], XYZ::new(5.0, 6.0, 3.0));
    assert_eq!(samples[2], XYZ::new(9.0, 18.0, 3.0));
}

#[test]
fn bezier_bounds_reuse_original_owner_and_contain_analytic_extremum() {
    let curve = ParametricCurve::Bezier {
        control_points: vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 2.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
    };
    let (point, derivative) = sample_generic(&curve, 0.5);
    assert_eq!(point, XYZ::new(1.0, 1.0, 0.0));
    assert_eq!(derivative, XYZ::new(2.0, 0.0, 0.0));
    let (lower, upper) = Curve::conservative_bounds(&curve, (0.25, 0.75)).unwrap();
    assert!(lower.x <= 0.5 && upper.x >= 1.5);
    assert!(lower.y <= 0.75 && upper.y >= 1.0);
}

#[test]
fn tiny_positive_weights_use_the_same_native_evaluator_and_certified_bounds() {
    let curve: ParametricCurve<f32> = ParametricCurve::BSpline {
        degree: 1,
        control_points: vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 0.0, 0.0)],
        knots: vec![2.0, 2.0, 5.0, 5.0],
        weights: vec![1e-20, 1e-20],
        closed: false,
    };
    assert!(curve.is_valid());
    assert_eq!(Curve::parameter_range(&curve), (2.0, 5.0));
    let (low, high) = Curve::conservative_bounds(&curve, (3., 4.)).expect("同一正权核已有证书");
    assert!(low.x <= 2. / 3. && high.x >= 4. / 3.);
    assert_eq!(curve.point_at(3.5), XYZ::new(1., 0., 0.));
}
