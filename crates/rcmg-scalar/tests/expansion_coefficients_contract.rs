//! 展开式低分量不能在进入唯一根隔离核时被丢弃。
use rcmg_scalar::{
    Expansion64 as E, ExpansionArithmetic, PolynomialError, RootIsolationOptions,
    RootIsolationTermination, isolate_expansion_roots,
};

#[test]
fn positive_sub_ulp_coefficient_prevents_a_false_repeated_root() {
    let constant = E::scalar(1.0).add(&E::scalar(2.0_f64.powi(-100)));
    assert_eq!(constant.estimate(), 1.0);
    let report = isolate_expansion_roots(
        &[constant, E::scalar(-2.0), E::scalar(1.0)],
        0.0,
        2.0,
        RootIsolationOptions::default(),
    )
    .unwrap();
    assert_eq!(report.termination, RootIsolationTermination::Converged);
    assert_eq!(report.distinct_root_count, 0);
    assert!(report.roots.is_empty());
}

#[test]
fn negative_sub_ulp_coefficient_keeps_two_nearby_distinct_roots() {
    let delta = 2.0_f64.powi(-50);
    let constant = E::scalar(1.0).sub(&E::scalar(delta * delta));
    assert_eq!(constant.estimate(), 1.0);
    let report = isolate_expansion_roots(
        &[constant, E::scalar(-2.0), E::scalar(1.0)],
        0.0,
        2.0,
        RootIsolationOptions {
            parameter_tolerance: 1e-16,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.termination, RootIsolationTermination::Converged);
    assert_eq!(report.distinct_root_count, 2);
    for (root, expected) in report.roots.iter().zip([1.0 - delta, 1.0 + delta]) {
        assert!(root.lower <= expected && expected <= root.upper);
    }
}

#[test]
fn expanded_input_uses_the_same_closed_interval_endpoint_rules() {
    let report = isolate_expansion_roots(
        &[E::scalar(1.0), E::scalar(-2.0), E::scalar(1.0)],
        1.0,
        1.0,
        RootIsolationOptions::default(),
    )
    .unwrap();
    assert_eq!(report.distinct_root_count, 1);
    assert_eq!(report.roots[0].estimate, 1.0);
    assert_eq!(report.roots[0].residual, 0.0);
}

#[test]
fn bounded_arithmetic_rejects_invalid_inputs_before_zero_shortcuts() {
    let mut arithmetic = ExpansionArithmetic::new();
    assert_eq!(
        arithmetic.mul(&E::scalar(0.0), &E::scalar(f64::NAN)),
        Err(PolynomialError::ArithmeticRange)
    );
    assert_eq!(
        arithmetic.scale_power(&E::scalar(1.0), i32::MAX),
        Err(PolynomialError::InvalidOptions)
    );
    assert_eq!(
        isolate_expansion_roots(&[], 0.0, 1.0, RootIsolationOptions::default()),
        Err(PolynomialError::InvalidCoefficients)
    );
}
