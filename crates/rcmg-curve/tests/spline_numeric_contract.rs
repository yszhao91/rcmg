//! 七域CM02—06：解析曲线、权重/节点不变性与原始红灯。
use rcmg_core::XYZ;
use rcmg_curve::{BSpline, NurbsCurve};

#[test]
fn positive_uniform_weight_scaling_preserves_curve_geometry() {
    let points = vec![XYZ::new(2.0_f64, 0.0, 0.0), XYZ::new(4.0, 0.0, 0.0)];
    let scaled = NurbsCurve::new(
        points,
        vec![2.0_f64.powi(-40); 2],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
    );
    assert!(
        (scaled.evaluate(0.5).x - 3.0).abs() <= 1.0e-12,
        "全体正权重乘同一常数不改变曲线"
    );
}

#[test]
fn affine_knot_scaling_preserves_curve_geometry() {
    let width = 2.0_f64.powi(-40);
    let scaled = NurbsCurve::uniform(
        vec![XYZ::new(2.0_f64, 0.0, 0.0), XYZ::new(4.0, 0.0, 0.0)],
        vec![0.0, 0.0, width, width],
        1,
    );
    assert!(
        (scaled.evaluate(width / 2.0).x - 3.0).abs() <= 1.0e-12,
        "合法非零节点宽度不能按绝对阈值当成重节点"
    );
}

#[test]
fn rational_curve_has_nonzero_derivatives_above_polynomial_degree() {
    // C(t)=2t/(1+t)，C''(1/2)=-32/27；齐次多项式次数并非有理函数导数上限。
    let rational = NurbsCurve::new(
        vec![XYZ::new(0.0_f64, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![1.0, 2.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
    );
    let derivative = rational.derivative(0.5, 2);
    assert!(
        (derivative.x + 32.0 / 27.0).abs() <= 1.0e-12,
        "实际二阶导数={derivative:?}"
    );
}

#[test]
fn open_uniform_spline_accepts_five_controls_at_degree_three() {
    // n=5,p=3 要求9个节点，包括唯一内节点1/2。
    let curve = BSpline::open_uniform((0..5).map(|i| XYZ::new(i as f32, 0.0, 0.0)).collect(), 3);
    assert_eq!(
        curve.knots(),
        &[0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0]
    );
}

#[test]
fn polynomial_spline_second_derivative_matches_quadratic() {
    // 二次Bezier y=2t(1-t)，所以y''=-4，x=2t所以x''=0。
    let curve = BSpline::new(
        vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
        vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        2,
    );
    let derivative = curve.derivative(0.5, 2);
    assert_eq!(derivative, XYZ::new(0.0, -4.0, 0.0));
}

#[test]
fn rational_weight_scale_preserves_value_and_derivative_jet() {
    for scale in [1.0e-300, 1.0, 1.0e300] {
        let curve = NurbsCurve::new(
            vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
            vec![scale, 2.0 * scale],
            vec![0.0, 0.0, 1.0, 1.0],
            1,
        );
        for t in [0.0_f64, 0.25, 0.5, 1.0] {
            assert!((curve.evaluate(t).x - 2.0 * t / (1.0 + t)).abs() < 1.0e-13);
            let mut factorial = 1.0;
            for order in 1..=8 {
                factorial *= order as f64;
                let sign = if order % 2 == 1 { 1.0 } else { -1.0 };
                let expected = sign * 2.0 * factorial / (1.0 + t).powi((order + 1) as i32);
                assert!((curve.derivative(t, order).x / expected - 1.0).abs() < 1.0e-12);
            }
        }
    }
}

#[test]
fn native_knot_scale_and_translation_preserve_derivative_chain_rule() {
    for (offset, width) in [
        (0.0, 2.0_f64.powi(-1020)),
        (0.0, 2.0_f64.powi(-40)),
        (2.0_f64.powi(40), 2.0_f64.powi(20)),
    ] {
        let curve = NurbsCurve::uniform(
            vec![XYZ::new(2.0, 0.0, 0.0), XYZ::new(4.0, 0.0, 0.0)],
            vec![offset, offset, offset + width, offset + width],
            1,
        );
        for fraction in [0.0, 0.25, 0.5, 1.0] {
            let t = offset + width * fraction;
            assert!((curve.evaluate(t).x - (2.0 + 2.0 * fraction)).abs() < 1.0e-13);
            assert!((curve.derivative(t, 1).x * width - 2.0).abs() < 1.0e-13);
        }
    }
}

#[test]
fn polynomial_and_unit_weight_nurbs_share_repeated_knot_behavior() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(3.0, -1.0, 0.0),
        XYZ::new(4.0, 0.0, 0.0),
    ];
    let knots = vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
    let plain = BSpline::new(points.clone(), knots.clone(), 2);
    let rational = NurbsCurve::uniform(points, knots, 2);
    assert_eq!(plain.evaluate(0.5), XYZ::new(2.0, 0.0, 0.0));
    for t in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        assert_eq!(plain.evaluate(t), rational.evaluate(t));
        for order in 1..=3 {
            assert_eq!(plain.derivative(t, order), rational.derivative(t, order));
        }
    }
}

#[test]
fn remote_extreme_weights_do_not_change_active_span_derivatives() {
    let line = NurbsCurve::new(
        vec![
            XYZ::new(0.0_f64, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
        vec![1.0e-200, 1.0e-200, 1.0e200],
        vec![0.0, 0.0, 1.0, 2.0, 2.0],
        1,
    );
    assert!((line.evaluate(0.5).x - 0.5).abs() < 1.0e-14);
    assert!((line.derivative(0.5, 1).x - 1.0).abs() < 1.0e-14);
    // 三次Greville控制点在首span精确表示C(t)=t；最后一权重不在其支撑内。
    let cubic = NurbsCurve::new(
        [0.0_f64, 1.0 / 3.0, 1.0, 5.0 / 3.0, 2.0]
            .into_iter()
            .map(|x| XYZ::new(x, 0.0, 0.0))
            .collect(),
        vec![1.0e-200, 1.0e-200, 1.0e-200, 1.0e-200, 1.0e200],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0, 2.0],
        3,
    );
    for t in [0.0, 0.25, 0.5, 0.75] {
        assert!((cubic.evaluate(t).x - t).abs() < 1.0e-13);
        assert!((cubic.derivative(t, 1).x - 1.0).abs() < 1.0e-13);
        assert!(cubic.derivative(t, 2).x.abs() < 1.0e-13);
    }
}

#[test]
fn native_endpoints_select_nonzero_one_sided_spans() {
    let points = (0..4)
        .map(|x| XYZ::new(x as f32, 0.0, 0.0))
        .collect::<Vec<_>>();
    for (knots, intercept) in [
        (vec![-1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 2.0], 1.0),
        (vec![-1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0], 0.0),
    ] {
        let plain = BSpline::new(points.clone(), knots.clone(), 2);
        let rational = NurbsCurve::uniform(points.clone(), knots.clone(), 2);
        for t in [0.0_f32, 0.25, 0.5, 1.0] {
            let expected = XYZ::new(intercept + 2.0 * t, 0.0, 0.0);
            assert_eq!(plain.evaluate(t), expected);
            assert_eq!(rational.evaluate(t), expected);
            assert_eq!(plain.derivative(t, 1), XYZ::new(2.0, 0.0, 0.0));
            assert_eq!(rational.derivative(t, 1), XYZ::new(2.0, 0.0, 0.0));
        }
        let (low, high) =
            rcmg_curve::nurbs::interval_control_bounds(&points, &[1.0; 4], &knots, 2, (0.0, 1.0))
                .unwrap();
        assert!(low.x <= intercept && high.x >= intercept + 2.0);
    }
}
