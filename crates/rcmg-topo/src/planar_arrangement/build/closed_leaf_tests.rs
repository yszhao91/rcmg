//! 单边真实闭叶不可因同端点丢弃；未知退化保原轨迹并报告。
use alloc::vec::Vec;

use super::super::{
    PlanarArrangement, PlanarArrangementCache, PlanarArrangementCurve, PlanarArrangementOptions,
    PlanarCurveChange, PlanarCurveInput, PlanarDiagnosticCode, PlanarDiagnosticSeverity,
    PlanarPointLocation, build_planar_arrangement, locate_planar_point,
    validate_planar_arrangement,
};

#[derive(Clone)]
struct Leaf {
    reverse: bool,
    constant: bool,
}
impl PlanarArrangementCurve for Leaf {
    fn parameter_range(&self) -> (f32, f32) {
        (-1.0, 1.0)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        if self.constant {
            return [0.0, 0.0];
        }
        let t = if self.reverse { -t } else { t };
        [t * t - 1.0, t * (t * t - 1.0)]
    }
    fn derivative(&self, t: f32) -> [f32; 2] {
        if self.constant {
            return [0.0, 0.0];
        }
        let sign = if self.reverse { -1.0 } else { 1.0 };
        let t = t * sign;
        [2.0 * t * sign, (3.0 * t * t - 1.0) * sign]
    }
    fn interval_is_degenerate(&self, _range: (f32, f32), _tol: f32) -> Option<bool> {
        self.constant.then_some(true)
    }
    fn intersections(
        &self,
        _other: &Self,
        _tol: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        Ok(crate::planar_arrangement::query_fixture_report(
            Vec::new(),
            self.parameter_range(),
            _other.parameter_range(),
        ))
    }
}
fn input(reverse: bool) -> PlanarCurveInput<&'static str, Leaf> {
    PlanarCurveInput {
        source_id: "leaf",
        curve: Leaf {
            reverse,
            constant: false,
        },
    }
}
fn options() -> PlanarArrangementOptions {
    PlanarArrangementOptions {
        tolerance: 1.0e-5,
        ..Default::default()
    }
}
fn assert_leaf(result: &PlanarArrangement<&str>) {
    assert!(
        validate_planar_arrangement(result).is_valid(),
        "{result:#?}"
    );
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.half_edges.len(), 2);
    assert_eq!(result.cycles.len(), 2);
    assert_eq!(result.faces.len(), 1);
    assert_eq!(
        result.cycles[result.faces[0].outer_cycle]
            .half_edge_ids
            .len(),
        1
    );
    // 独立解析积分为8/15；旧16步Simpson的quartic截断偏差恰为1/30720。
    // 这里只锁定旧积分行为而非承诺几何精度，真面积误差仍必须可见。
    let observed = f64::from(result.faces[0].signed_area);
    assert!((observed - (8.0 / 15.0 + 1.0 / 30720.0)).abs() < 2.0e-6);
    assert!((observed - 8.0 / 15.0).abs() > 2.0e-5);
    assert!(result.faces[0].inner_cycles.is_empty());
    assert!(result.diagnostics.iter().any(|d| {
        d.code == PlanarDiagnosticCode::UncertifiedInterval
            && d.severity == PlanarDiagnosticSeverity::Warning
    }));
    assert!(
        !result
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::ZeroLengthEdge)
    );
}

#[test]
fn unknown_nonzero_closed_interval_keeps_one_edge_leaf_and_independent_area_both_directions() {
    for reverse in [false, true] {
        let inputs = [input(reverse)];
        let result = build_planar_arrangement(&inputs, options());
        assert_leaf(&result);
        assert!(matches!(
            locate_planar_point(&result, &inputs, [-0.5, 0.0], 1.0e-5),
            PlanarPointLocation::Face { .. }
        ));
        assert_eq!(
            locate_planar_point(&result, &inputs, [-0.5, 1.0], 1.0e-5),
            PlanarPointLocation::Outside
        );
        for (index, edge) in result.half_edges.iter().enumerate() {
            assert_eq!(edge.origin, edge.target);
            assert_eq!(edge.next, Some(index));
            assert_eq!(edge.previous, Some(index));
            assert_eq!(result.half_edges[edge.twin].twin, index);
            assert_eq!(edge.source_id, "leaf");
        }
    }
}

#[test]
fn cold_update_remove_restore_preserves_unknown_closed_leaf_without_cut_samples() {
    let mut cache = PlanarArrangementCache::build([input(false)], options());
    for reverse in [false, true, false] {
        cache.update([PlanarCurveChange::Upsert(input(reverse))]);
        let cold = PlanarArrangementCache::build([input(reverse)], options());
        assert_eq!(cache.arrangement(), cold.arrangement());
        assert_leaf(cache.arrangement());
        cache.update([PlanarCurveChange::Remove("leaf")]);
        assert!(cache.arrangement().nodes.is_empty());
        assert!(cache.arrangement().faces.is_empty());
        cache.update([PlanarCurveChange::Upsert(input(reverse))]);
        assert_eq!(cache.arrangement(), cold.arrangement());
    }
}

#[test]
fn certified_constant_is_removed_but_unknown_fixed_quarter_alias_is_retained() {
    let constant = PlanarCurveInput {
        source_id: "constant",
        curve: Leaf {
            reverse: false,
            constant: true,
        },
    };
    let result = build_planar_arrangement(&[constant], options());
    assert!(result.nodes.is_empty() && result.half_edges.is_empty() && result.faces.is_empty());
    assert!(
        result
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::ZeroLengthEdge)
    );
    assert!(result.diagnostics.iter().any(|d| matches!(
        &d.intersection_query,
        Some(Ok(ranges)) if ranges.iter().any(|r| r.reason == rcmg_curve::UnresolvedReason::SelfIntersectionCoverage)
    )));

    #[derive(Clone)]
    struct Alias;
    impl PlanarArrangementCurve for Alias {
        fn parameter_range(&self) -> (f32, f32) {
            (0.0, 1.0)
        }
        fn point(&self, t: f32) -> [f32; 2] {
            let p = 256.0
                * [0.0, 0.25, 0.5, 0.75, 1.0]
                    .iter()
                    .map(|r| t - r)
                    .product::<f32>();
            [p, t * p]
        }
        fn derivative(&self, t: f32) -> [f32; 2] {
            let roots = [0.0, 0.25, 0.5, 0.75, 1.0];
            let p = self.point(t)[0];
            let derivative = 256.0
                * (0..5)
                    .map(|skip| {
                        roots
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| *i != skip)
                            .map(|(_, r)| t - r)
                            .product::<f32>()
                    })
                    .sum::<f32>();
            [derivative, p + t * derivative]
        }
        fn intersections(
            &self,
            _other: &Self,
            _tol: f32,
        ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError>
        {
            Ok(crate::planar_arrangement::query_fixture_report(
                Vec::new(),
                self.parameter_range(),
                _other.parameter_range(),
            ))
        }
    }
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        assert_eq!(Alias.point(t), [0.0, 0.0]);
    }
    assert_ne!(Alias.point(0.125), [0.0, 0.0]);
    let result = build_planar_arrangement(
        &[PlanarCurveInput {
            source_id: "alias",
            curve: Alias,
        }],
        options(),
    );
    assert!(
        !result.half_edges.is_empty(),
        "固定四分相等不能让整个来源消失"
    );
    assert!(
        result
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::UncertifiedInterval)
    );
    assert!(
        !result
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::ZeroLengthEdge)
    );
}

#[test]
fn single_edge_cycles_reject_broken_twin_previous_and_native_interval() {
    let inputs = [input(false)];
    let original = build_planar_arrangement(&inputs, options());
    for case in 0..3 {
        let mut malformed = original.clone();
        malformed.cycles.clear();
        malformed.faces.clear();
        malformed.unbounded_cycles.clear();
        for edge in &mut malformed.half_edges {
            edge.cycle = None;
            edge.face = None;
        }
        match case {
            0 => malformed.half_edges[0].twin = 0,
            1 => malformed.half_edges[0].previous = None,
            _ => malformed.half_edges[0].parameter_end = 0.0,
        }
        super::cycles::trace_cycles(&inputs, &mut malformed, 1.0e-10, 1.0e-5, None);
        assert!(malformed.diagnostics.iter().any(|d| {
            d.code == PlanarDiagnosticCode::UncertifiedInterval
                && d.severity == PlanarDiagnosticSeverity::Error
        }));
        assert!(malformed.half_edges[0].cycle.is_none());
    }
}
