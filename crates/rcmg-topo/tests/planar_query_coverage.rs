//! 真实ParametricCurve报告跨Topo全建/增量生命周期，不丢错误、不复制旧警告。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use rcmg_topo::planar_arrangement::*;
fn input(id: &'static str, y: f32) -> PlanarCurveInput<&'static str, ParametricCurve> {
    PlanarCurveInput {
        source_id: id,
        curve: ParametricCurve::Bezier {
            control_points: vec![XYZ::new(-1., y, 0.), XYZ::new(1., y, 0.)],
        },
    }
}
#[test]
fn real_empty_partial_pair_is_visible_and_removal_does_not_keep_a_stale_warning() {
    let first = input("a", 0.);
    let second = input("b", 2.);
    let mut cache =
        PlanarArrangementCache::build([first, second.clone()], PlanarArrangementOptions::default());
    let diagnostics = &cache.arrangement().diagnostics;
    let pairs: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.code == PlanarDiagnosticCode::IntersectionQuery)
        .collect();
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].severity, PlanarDiagnosticSeverity::Warning);
    let Some(Ok(ranges)) = &pairs[0].intersection_query else {
        panic!("原生区间必须保留")
    };
    assert_eq!(ranges[0].ranges, [(0., 1.); 2]);
    cache.update([PlanarCurveChange::Remove("a")]);
    let fresh = PlanarArrangementCache::build([second], PlanarArrangementOptions::default());
    assert_eq!(cache.arrangement(), fresh.arrangement());
    assert!(
        cache
            .arrangement()
            .diagnostics
            .iter()
            .all(|d| d.code != PlanarDiagnosticCode::IntersectionQuery)
    );
}
#[test]
fn invalid_curve_pair_is_a_typed_query_error_and_recovers_after_replace() {
    let first = input("a", 0.);
    let bad = input("b", f32::NAN);
    let mut cache =
        PlanarArrangementCache::build([first, bad], PlanarArrangementOptions::default());
    assert!(cache.arrangement().diagnostics.iter().any(|d| d.code
        == PlanarDiagnosticCode::IntersectionQuery
        && d.intersection_query == Some(Err(rcmg_curve::CurveIntersectionError::InvalidInput))
        && d.severity == PlanarDiagnosticSeverity::Error));
    cache.update([PlanarCurveChange::Upsert(input("b", 2.))]);
    assert!(
        cache
            .arrangement()
            .diagnostics
            .iter()
            .filter_map(|d| d.intersection_query.as_ref())
            .all(Result::is_ok)
    );
}
