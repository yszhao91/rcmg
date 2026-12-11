//! 商法则不能先算分母平方/倒数高次幂；可表示的抵消导数也必须保留。
use rcmg_calculus::{evaluate_value_and_jacobian, evaluate_value_jacobian_hessians};

#[test]
fn self_quotient_has_exact_zero_derivatives_at_large_and_small_finite_scales() {
    for x in [1e-200, 1e-100, 1.0, 1e100, 1e200] {
        let first =
            evaluate_value_and_jacobian(&[x], |v| vec![v[0].clone() / v[0].clone()]).unwrap();
        assert_eq!(first.values[0], 1.0);
        assert_eq!(first.jacobian.to_dense().unwrap()[(0, 0)], 0.0, "scale={x}");
        let second =
            evaluate_value_jacobian_hessians(&[x], |v| vec![v[0].clone() / v[0].clone()]).unwrap();
        assert_eq!(second.values[0], 1.0);
        assert_eq!(
            second.jacobian.to_dense().unwrap()[(0, 0)],
            0.0,
            "scale={x}"
        );
        assert_eq!(
            second.hessians[0].to_dense().unwrap()[(0, 0)],
            0.0,
            "scale={x}"
        );
    }
}

#[test]
fn variable_denominator_keeps_independent_mixed_derivatives() {
    let out = evaluate_value_jacobian_hessians(&[6.0, 2.0], |v| vec![v[0].clone() / v[1].clone()])
        .unwrap();
    assert_eq!(out.values[0], 3.0);
    let jac = out.jacobian.to_dense().unwrap();
    assert_eq!(jac[(0, 0)], 0.5);
    assert_eq!(jac[(0, 1)], -1.5);
    let h = out.hessians[0].to_dense().unwrap();
    assert_eq!(h[(0, 0)], 0.0);
    assert_eq!(h[(0, 1)], -0.25);
    assert_eq!(h[(1, 1)], 1.5);
}
