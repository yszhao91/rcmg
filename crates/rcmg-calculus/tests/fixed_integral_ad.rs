//! 固定求积的同一数据/数值核；用Leibniz公式核对活动边界，不能只测积分值。
use core::convert::Infallible;
use rcmg_calculus::{
    FixedRule, SecondOrderDual64, evaluate_value_jacobian_hessians, integrate_fixed_with,
};

#[test]
fn moving_bounds_keep_independent_first_and_second_derivatives() {
    let result = evaluate_value_jacobian_hessians(&[2.0, 3.0], |v| {
        vec![
            integrate_fixed_with(
                |x| Ok::<_, Infallible>(x.clone() * x),
                v[0].clone(),
                v[1].clone(),
                FixedRule::Simpson { intervals: 4 },
                5,
            )
            .unwrap(),
        ]
    })
    .unwrap();
    assert!((result.values[0] - 19.0 / 3.0).abs() < 1e-14);
    let jac = result.jacobian.to_dense().unwrap();
    let h = result.hessians[0].to_dense().unwrap();
    assert!((jac[(0, 0)] + 4.0).abs() < 1e-13);
    assert!((jac[(0, 1)] - 9.0).abs() < 1e-13);
    for (i, j, expected) in [(0, 0, -4.0), (1, 1, 6.0), (0, 1, 0.0), (1, 0, 0.0)] {
        assert!((h[(i, j)] - expected).abs() < 1e-13);
    }
}

#[test]
fn coincident_values_do_not_erase_moving_boundary_gradient() {
    for rule in [
        FixedRule::Trapezoidal { intervals: 4 },
        FixedRule::Simpson { intervals: 4 },
        FixedRule::GaussLegendre5,
    ] {
        let result = evaluate_value_jacobian_hessians(&[2.0, 2.0], |v| {
            vec![
                integrate_fixed_with(
                    |_| Ok::<_, Infallible>(SecondOrderDual64::constant(1.0)),
                    v[0].clone(),
                    v[1].clone(),
                    rule,
                    5,
                )
                .unwrap(),
            ]
        })
        .unwrap();
        assert_eq!(result.values[0], 0.0);
        let jac = result.jacobian.to_dense().unwrap();
        assert!((jac[(0, 0)] + 1.0).abs() < 1e-14);
        assert!((jac[(0, 1)] - 1.0).abs() < 1e-14);
        assert!(
            result.hessians[0]
                .to_dense()
                .unwrap()
                .as_slice()
                .iter()
                .all(|v| *v == 0.0)
        );
    }
}

#[test]
fn identical_active_bounds_remain_exact_zero_without_callback() {
    let result = evaluate_value_jacobian_hessians(&[2.0], |v| {
        vec![
            integrate_fixed_with(
                |_| -> Result<SecondOrderDual64, Infallible> { panic!("零域不能求值") },
                v[0].clone(),
                v[0].clone(),
                FixedRule::GaussLegendre5,
                0,
            )
            .unwrap(),
        ]
    })
    .unwrap();
    assert_eq!(result.values[0], 0.0);
    assert_eq!(result.jacobian.to_dense().unwrap()[(0, 0)], 0.0);
}

#[test]
fn midpoint_keeps_large_finite_value_and_both_boundary_derivatives() {
    let result = evaluate_value_jacobian_hessians(&[1e308, 1e308], |v| {
        vec![v[0].clone().midpoint(v[1].clone())]
    })
    .unwrap();
    assert_eq!(result.values[0], 1e308);
    let jac = result.jacobian.to_dense().unwrap();
    assert_eq!(jac[(0, 0)], 0.5);
    assert_eq!(jac[(0, 1)], 0.5);
}
