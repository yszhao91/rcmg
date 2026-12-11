//! 独立角度解析式核验；不把可表示的非零梯度静默变成零。
use rcmg_calculus::{
    SecondOrderDual64, evaluate_value_and_jacobian, evaluate_value_jacobian_hessians,
};

#[test]
fn atan2_first_derivatives_keep_large_and_small_representable_scales() {
    for scale in [1e-200, 1.0, 1e200] {
        let out = evaluate_value_and_jacobian(&[scale, scale], |v| {
            vec![v[0].clone().atan2(v[1].clone())]
        })
        .unwrap();
        let jac = out.jacobian.to_dense().unwrap();
        assert!((jac[(0, 0)] / (0.5 / scale) - 1.0).abs() < 2e-15);
        assert!((jac[(0, 1)] / (-0.5 / scale) - 1.0).abs() < 2e-15);
        assert_eq!(out.values[0], core::f64::consts::FRAC_PI_4);
    }
}

#[test]
fn atan2_composed_hessian_is_independent_of_positive_coordinate_scale() {
    for scale in [1e-200, 1.0, 1e200] {
        let out = evaluate_value_jacobian_hessians(&[1.0, 1.0], |v| {
            let factor = SecondOrderDual64::constant(scale);
            vec![(v[0].clone() * factor.clone()).atan2(v[1].clone() * factor)]
        })
        .unwrap();
        let j = out.jacobian.to_dense().unwrap();
        let h = out.hessians[0].to_dense().unwrap();
        assert!((j[(0, 0)] - 0.5).abs() < 2e-15);
        assert!((j[(0, 1)] + 0.5).abs() < 2e-15);
        assert!((h[(0, 0)] + 0.5).abs() < 2e-15);
        assert!((h[(1, 1)] - 0.5).abs() < 2e-15);
        assert_eq!(h[(0, 1)], 0.0);
    }
}

#[test]
fn atan2_anisotropic_input_keeps_representable_partial_derivative() {
    let out =
        evaluate_value_and_jacobian(&[1e-200, 1e200], |v| vec![v[0].clone().atan2(v[1].clone())])
            .unwrap();
    let j = out.jacobian.to_dense().unwrap();
    assert!((j[(0, 0)] / 1e-200 - 1.0).abs() < 2e-15);
    assert_eq!(j[(0, 1)], 0.0);
}

#[test]
fn atan2_normalization_preserves_upstream_hessian_and_all_quadrants() {
    for scale in [1e-200, 1.0, 1e200] {
        let out = evaluate_value_jacobian_hessians(&[1.0, 2.0], |v| {
            let (a, b) = (v[0].clone(), v[1].clone());
            let factor = SecondOrderDual64::constant(scale);
            let two = SecondOrderDual64::constant(2.0);
            let y = (a.clone() * a.clone() + two.clone() * b.clone()) * factor.clone();
            let x = (two * a + b.clone() * b) * factor;
            vec![y.atan2(x)]
        })
        .unwrap();
        let j = out.jacobian.to_dense().unwrap();
        let h = out.hessians[0].to_dense().unwrap();
        for (actual, expected) in [
            (j[(0, 0)], 2.0 / 61.0),
            (j[(0, 1)], -8.0 / 61.0),
            (h[(0, 0)], 644.0 / 3721.0),
            (h[(0, 1)], 108.0 / 3721.0),
            (h[(1, 1)], -66.0 / 3721.0),
        ] {
            assert!((actual - expected).abs() < 3e-15);
        }
        for y in [-3.0, 3.0] {
            for x in [-4.0, 4.0] {
                let out = evaluate_value_and_jacobian(&[y * scale, x * scale], |v| {
                    vec![v[0].clone().atan2(v[1].clone())]
                })
                .unwrap();
                let j = out.jacobian.to_dense().unwrap();
                assert!((j[(0, 0)] / (x / 25.0 / scale) - 1.0).abs() < 3e-15);
                assert!((j[(0, 1)] / (-y / 25.0 / scale) - 1.0).abs() < 3e-15);
            }
        }
    }
}

#[test]
fn atan2_undefined_origin_and_unrepresentable_hessian_are_explicit_errors() {
    assert!(
        evaluate_value_and_jacobian(&[0.0, 0.0], |v| { vec![v[0].clone().atan2(v[1].clone())] })
            .is_err()
    );
    assert!(
        evaluate_value_jacobian_hessians(&[1e-200, 1e-200], |v| {
            vec![v[0].clone().atan2(v[1].clone())]
        })
        .is_err()
    );
}
