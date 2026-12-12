//! 真实自交报告在同一Topo缓存中的移除/替换，不保过期来源状态。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use rcmg_topo::planar_arrangement::*;

fn input(looping: bool) -> PlanarCurveInput<&'static str, ParametricCurve> {
    let p = |x, y| XYZ::new(x, y, 0.);
    PlanarCurveInput {
        source_id: "original",
        curve: ParametricCurve::Bezier {
            control_points: if looping {
                vec![p(0., 0.), p(13., 3.), p(0., 3.), p(9., 0.)]
            } else {
                vec![p(0., 0.), p(1., 0.)]
            },
        },
    }
}
#[test]
fn replacing_self_source_clears_its_original_unknown_ranges_and_matches_fresh_graph() {
    let mut cache =
        PlanarArrangementCache::build([input(true)], PlanarArrangementOptions::default());
    assert!(cache.arrangement().diagnostics.iter().any(|d| d.source_ids == ["original"] && matches!(&d.intersection_query, Some(Ok(ranges)) if ranges.iter().any(|r| r.reason == rcmg_curve::UnresolvedReason::SelfIntersectionCoverage))));
    cache.update([PlanarCurveChange::Upsert(input(false))]);
    let fresh = PlanarArrangementCache::build([input(false)], PlanarArrangementOptions::default());
    assert_eq!(cache.arrangement(), fresh.arrangement());
    assert!(
        cache
            .arrangement()
            .diagnostics
            .iter()
            .all(|d| d.intersection_query.is_none())
    );
    cache.update([PlanarCurveChange::Remove("original")]);
    assert!(cache.arrangement().diagnostics.is_empty());
}
