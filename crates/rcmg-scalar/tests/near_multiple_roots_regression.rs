//! 二进制可精确表达的近重根，不能被系数容差改写为重复根。

use rcmg_scalar::{Polynomial64, RootIsolationOptions, isolate_real_roots};

#[test]
fn distinct_near_roots_survive_default_coefficient_tolerance() {
    let separation = 2.0_f64.powi(-24);
    let polynomial =
        Polynomial64::new(vec![1.0 - separation * separation, -2.0, 1.0], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, 0.0, 2.0, RootIsolationOptions::default()).unwrap();
    assert_eq!(report.distinct_root_count, 2, "真实近根被合并：{report:?}");
    assert_eq!(report.roots.len(), 2);
    for (root, expected) in report
        .roots
        .iter()
        .zip([1.0 - separation, 1.0 + separation])
    {
        assert!((root.estimate - expected).abs() <= 1e-10);
    }
}

#[test]
fn positive_near_double_root_polynomial_has_no_real_root() {
    let polynomial = Polynomial64::new(vec![1.0 + 2.0_f64.powi(-48), -2.0, 1.0], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, 0.0, 2.0, RootIsolationOptions::default()).unwrap();
    assert_eq!(
        report.distinct_root_count, 0,
        "正多项式被容差改造出了根：{report:?}"
    );
    assert!(report.roots.is_empty());
}

#[test]
fn true_double_root_still_counts_once() {
    let polynomial = Polynomial64::new(vec![1.0, -2.0, 1.0], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, 0.0, 2.0, RootIsolationOptions::default()).unwrap();
    assert_eq!(report.distinct_root_count, 1);
    assert_eq!(report.roots.len(), 1);
    assert!((report.roots[0].estimate - 1.0).abs() <= 1e-10);
}
