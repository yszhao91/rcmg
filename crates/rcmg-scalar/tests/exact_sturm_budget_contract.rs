//! 精确符号的多重根、共享端点和预算负控。
use rcmg_scalar::{Polynomial64, PolynomialError, RootIsolationOptions, isolate_real_roots};

#[test]
fn repeated_roots_at_subdivision_boundaries_are_counted_once() {
    // x²(x-1)²：每个根是二重根，中点/端点处整条Sturm链可以同时归零。
    let polynomial = Polynomial64::new(vec![0.0, 0.0, 1.0, -2.0, 1.0], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, -1.0, 1.0, RootIsolationOptions::default()).unwrap();
    assert_eq!(report.distinct_root_count, 2);
    assert_eq!(report.roots.len(), 2);
    assert_eq!(report.roots[0].estimate, 0.0);
    assert_eq!(report.roots[1].estimate, 1.0);
}

#[test]
fn work_and_arithmetic_limits_are_explicit_errors() {
    let mut coefficients = vec![0.0; 18];
    coefficients[0] = -1.0;
    coefficients[17] = 1.0;
    let polynomial = Polynomial64::new(coefficients, 0.0).unwrap();
    assert_eq!(
        isolate_real_roots(&polynomial, 0.0, 2.0, RootIsolationOptions::default()),
        Err(PolynomialError::WorkLimit)
    );
    let polynomial = Polynomial64::new(vec![-1.0, 1.0], 0.0).unwrap();
    assert_eq!(
        isolate_real_roots(&polynomial, -1e200, 1e200, RootIsolationOptions::default()),
        Err(PolynomialError::ArithmeticRange)
    );
}

#[test]
fn tiny_nonzero_constant_is_not_zero_polynomial() {
    let polynomial = Polynomial64::new(vec![1e-30], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, -1.0, 1.0, RootIsolationOptions::default()).unwrap();
    assert!(report.roots.is_empty());
}
