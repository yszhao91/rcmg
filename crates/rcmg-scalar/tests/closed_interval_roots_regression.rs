//! 环面求交公共依赖验收：闭区间端点属于解集，预算耗尽必须可辨别。

use rcmg_scalar::{
    Polynomial64, RootIsolationOptions, RootIsolationTermination, isolate_real_roots,
};

#[test]
fn root_at_closed_lower_endpoint_is_returned() {
    let polynomial = Polynomial64::new(vec![-1.0, 1.0], 0.0).unwrap();
    let report = isolate_real_roots(&polynomial, 1.0, 2.0, RootIsolationOptions::default())
        .expect("有限一次多项式必须可以隔离");
    assert_eq!(report.distinct_root_count, 1);
    assert_eq!(report.roots.len(), 1);
    assert!((report.roots[0].estimate - 1.0).abs() <= 1e-10);
}

#[test]
fn root_at_closed_upper_endpoint_remains_returned() {
    let polynomial = Polynomial64::new(vec![-1.0, 1.0], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, 0.0, 1.0, RootIsolationOptions::default()).unwrap();
    assert_eq!(report.distinct_root_count, 1);
    assert_eq!(report.roots.len(), 1);
    assert!((report.roots[0].estimate - 1.0).abs() <= 1e-10);
}

#[test]
fn singleton_closed_interval_retains_its_root() {
    let polynomial = Polynomial64::new(vec![-1.0, 1.0], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, 1.0, 1.0, RootIsolationOptions::default()).unwrap();
    assert_eq!(report.distinct_root_count, 1);
    assert_eq!(report.roots.len(), 1);
    assert_eq!(report.roots[0].estimate, 1.0);
}

#[test]
fn tangent_root_at_lower_endpoint_survives_square_free_reduction() {
    // (t - 1)^2：与曲面相切时即使没有符号变化，也存在真实交点。
    let polynomial = Polynomial64::new(vec![1.0, -2.0, 1.0], 0.0).unwrap();
    let report =
        isolate_real_roots(&polynomial, 1.0, 2.0, RootIsolationOptions::default()).unwrap();
    assert_eq!(report.distinct_root_count, 1);
    assert_eq!(report.roots.len(), 1);
    assert!((report.roots[0].estimate - 1.0).abs() <= 1e-10);
    assert_eq!(report.roots[0].multiplicity, 2);
}

#[test]
fn insufficient_subdivision_budget_is_not_convergence() {
    let polynomial = Polynomial64::new(vec![-2.0, 0.0, 1.0], 0.0).unwrap();
    let report = isolate_real_roots(
        &polynomial,
        0.0,
        2.0,
        RootIsolationOptions {
            max_subdivisions: 1,
            parameter_tolerance: 1e-12,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        report.termination,
        RootIsolationTermination::SubdivisionLimit
    );
    assert_eq!(report.distinct_root_count, 1);
    assert_eq!(report.roots.len(), 1);
    assert!(report.roots[0].upper - report.roots[0].lower > 1e-12);
}
