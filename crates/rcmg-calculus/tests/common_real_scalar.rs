//! 同一Core归约承载普通实数和拥有梯度的标量；解析一/二阶值独立核对。
use rcmg_calculus::{evaluate_value_and_jacobian, evaluate_value_jacobian_hessians};
use rcmg_traits::DifferentiableScalar;

fn norm<S: DifferentiableScalar>(values: &[S]) -> Vec<S> {
    vec![rcmg_core::reduction::norm(values.iter().cloned())]
}

#[test]
fn shared_scaled_norm_has_the_analytic_gradient_and_hessian() {
    let first = evaluate_value_and_jacobian(&[3.0, 4.0], norm).unwrap();
    assert_eq!(first.values.as_slice(), &[5.0]);
    let jac = first.jacobian.to_dense().unwrap();
    assert!((jac[(0, 0)] - 0.6).abs() < 1e-14);
    assert!((jac[(0, 1)] - 0.8).abs() < 1e-14);
    let second = evaluate_value_jacobian_hessians(&[3.0, 4.0], norm).unwrap();
    let h = second.hessians[0].to_dense().unwrap();
    for (row, values) in [[16.0 / 125.0, -12.0 / 125.0], [-12.0 / 125.0, 9.0 / 125.0]]
        .iter()
        .enumerate()
    {
        for column in 0..2 {
            assert!((h[(row, column)] - values[column]).abs() < 1e-14);
        }
    }
}

#[test]
fn real_scalar_preserves_native_precision_and_noncopy_storage() {
    assert_eq!(<f32 as DifferentiableScalar>::precision_bits(), 24);
    assert_eq!(<f64 as DifferentiableScalar>::precision_bits(), 53);
    assert_eq!(<f32 as DifferentiableScalar>::constant(1e8 + 1.0), 1e8);
    assert_eq!(
        <f64 as DifferentiableScalar>::constant(1e8 + 1.0),
        1e8 + 1.0
    );
    assert!(
        (rcmg_core::reduction::norm([3e200_f64, 4e200].into_iter()) / 5e200 - 1.0).abs() < 1e-15
    );
    assert_eq!(<f32 as DifferentiableScalar>::abs_value(-0.0).to_bits(), 0);
}

#[test]
fn periodic_branch_keeps_variable_modulus_gradient_and_hessian() {
    let out = evaluate_value_jacobian_hessians(&[5.25, 2.0], |v| {
        vec![(v[0].clone() * v[0].clone()).rem_euclid(v[1].clone())]
    })
    .unwrap();
    assert_eq!(out.values.as_slice(), &[1.5625]);
    let jac = out.jacobian.to_dense().unwrap();
    assert_eq!(jac[(0, 0)], 10.5);
    assert_eq!(jac[(0, 1)], -13.0);
    let h = out.hessians[0].to_dense().unwrap();
    assert_eq!(h[(0, 0)], 2.0);
    assert_eq!(h[(0, 1)], 0.0);
    assert_eq!(h[(1, 1)], 0.0);
}

#[test]
fn large_periodic_argument_with_constant_period_does_not_erase_gradient() {
    let out = evaluate_value_and_jacobian(&[1e200], |v| {
        vec![
            v[0].clone()
                .rem_euclid(rcmg_calculus::Dual64::constant(1e-200)),
        ]
    })
    .unwrap();
    assert!(out.values[0] >= 0.0 && out.values[0] < 1e-200);
    assert_eq!(out.jacobian.to_dense().unwrap()[(0, 0)], 1.0);
}
