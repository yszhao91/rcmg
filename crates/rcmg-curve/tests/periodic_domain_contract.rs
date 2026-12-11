//! 原生域内不允许周期算术改写参数，区间证书与真实求值必须一致。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
#[test]
fn certified_constant_native_interval_cannot_jump_before_the_actual_period_end() {
    let c = ParametricCurve::<f64>::BSpline {
        degree: 1,
        control_points: vec![XYZ::ZERO, XYZ::new(3., 0., 0.), XYZ::new(3., 0., 0.)],
        knots: vec![-1e16, -1e16, 0., 5., 5.],
        weights: vec![1.; 3],
        closed: true,
    };
    assert!(c.is_valid());
    assert_eq!(c.planar_interval_is_degenerate((2., 4.), 0.1), Some(true));
    assert_eq!(c.point_at(2.), XYZ::new(3., 0., 0.));
    assert_eq!(
        c.point_at(4.),
        XYZ::new(3., 0., 0.),
        "within-domain4 must not alias native start before end5"
    );
    assert_eq!(c.point_at(5.), XYZ::ZERO);
}
#[test]
fn f32_native_values_inside_wide_period_are_not_rounded_to_another_parameter() {
    let c = ParametricCurve::<f32>::BSpline {
        degree: 1,
        control_points: vec![XYZ::ZERO, XYZ::new(3., 0., 0.), XYZ::new(6., 0., 0.)],
        knots: vec![-1e8, -1e8, 0., 5., 5.],
        weights: vec![1.; 3],
        closed: true,
    };
    assert!(c.is_valid());
    let point = c.point_at(4.);
    assert!((point.x - 5.4).abs() < 1e-6, "{point:?}");
}

#[test]
fn wide_period_native_identity_preserves_shared_ad_and_mixed_hessian() {
    use rcmg_calculus::{SecondOrderDual64, evaluate_value_jacobian_hessians};
    let result = evaluate_value_jacobian_hessians(&[4., 6.], |v| {
        let c = SecondOrderDual64::constant;
        let curve = ParametricCurve::BSpline {
            degree: 1,
            control_points: vec![
                XYZ::new(c(0.), c(0.), c(0.)),
                XYZ::new(c(3.), c(0.), c(0.)),
                XYZ::new(v[1].clone(), c(0.), c(0.)),
            ],
            knots: vec![c(-1e16), c(-1e16), c(0.), c(5.), c(5.)],
            weights: vec![c(1.); 3],
            closed: true,
        };
        vec![curve.point_at(v[0].clone()).x]
    })
    .unwrap();
    assert!((result.values[0] - 5.4).abs() < 1e-14);
    let j = result.jacobian.to_dense().unwrap();
    let h = result.hessians[0].to_dense().unwrap();
    assert!((j[(0, 0)] - 0.6).abs() < 1e-14);
    assert!((j[(0, 1)] - 0.8).abs() < 1e-14);
    assert!(h[(0, 0)].abs() < 1e-14);
    assert!(h[(1, 1)].abs() < 1e-14);
    assert!((h[(0, 1)] - 0.2).abs() < 1e-14);
    assert!((h[(1, 0)] - 0.2).abs() < 1e-14);
}
