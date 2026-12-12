//! 全量/增量求交证据必须经过同一有限性与几何残差准入。
use alloc::vec::Vec;

use super::{
    PlanarArrangementCache, PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveChange,
    PlanarCurveInput, PlanarCurveIntersection, PlanarDiagnosticCode,
};

#[derive(Clone, Copy)]
enum Shape {
    Horizontal,
    Vertical,
    SelfCrossing,
}

#[derive(Clone)]
struct Curve {
    shape: Shape,
    missing_t2: bool,
    pair_hits: Vec<PlanarCurveIntersection>,
    self_hits: Vec<PlanarCurveIntersection>,
}

impl PlanarArrangementCurve for Curve {
    fn parameter_range(&self) -> (f32, f32) {
        if matches!(self.shape, Shape::SelfCrossing) {
            (-2.0, 2.0)
        } else {
            (0.0, 1.0)
        }
    }
    fn point(&self, t: f32) -> [f32; 2] {
        match self.shape {
            Shape::Horizontal => [2.0 * t - 1.0, 0.0],
            Shape::Vertical => [0.0, 2.0 * t - 1.0],
            Shape::SelfCrossing => [t * t - 1.0, t * (t * t - 1.0)],
        }
    }
    fn derivative(&self, t: f32) -> [f32; 2] {
        match self.shape {
            Shape::Horizontal => [2.0, 0.0],
            Shape::Vertical => [0.0, 2.0],
            Shape::SelfCrossing => [2.0 * t, 3.0 * t * t - 1.0],
        }
    }
    fn intersections(
        &self,
        _other: &Self,
        _tolerance: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        let mut report = crate::planar_arrangement::query_fixture_report(
            self.pair_hits.clone(),
            self.parameter_range(),
            _other.parameter_range(),
        );
        if self.missing_t2 {
            for hit in &mut report.intersections {
                hit.t2 = None;
            }
        }
        Ok(report)
    }
    fn self_intersections(
        &self,
        _tolerance: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        Ok(super::query_fixture_report(
            self.self_hits.clone(),
            self.parameter_range(),
            self.parameter_range(),
        ))
    }
}

fn input(id: &'static str, shape: Shape) -> PlanarCurveInput<&'static str, Curve> {
    PlanarCurveInput {
        source_id: id,
        curve: Curve {
            shape,
            missing_t2: false,
            pair_hits: Vec::new(),
            self_hits: Vec::new(),
        },
    }
}

fn hit(first: f32, second: f32) -> PlanarCurveIntersection {
    PlanarCurveIntersection {
        point: [0.0, 0.0],
        first_parameter: first,
        second_parameter: second,
        tangent: false,
    }
}

fn invalid_hits(valid: PlanarCurveIntersection) -> Vec<PlanarCurveIntersection> {
    let mut hits = Vec::new();
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        hits.push(PlanarCurveIntersection {
            first_parameter: invalid,
            ..valid
        });
        hits.push(PlanarCurveIntersection {
            second_parameter: invalid,
            ..valid
        });
        for axis in 0..2 {
            let mut value = valid;
            value.point[axis] = invalid;
            hits.push(value);
        }
    }
    // 参数虽有限，交点却偏离两条曲线；不能成为拓扑切点。
    hits.push(PlanarCurveIntersection {
        point: [0.125, 0.25],
        ..valid
    });
    // 点位于一条曲线上不足以通过准入，另一条也必须满足同一残差预算。
    hits.push(PlanarCurveIntersection {
        first_parameter: valid.first_parameter + 0.125,
        ..valid
    });
    hits.push(PlanarCurveIntersection {
        second_parameter: valid.second_parameter + 0.125,
        ..valid
    });
    hits
}

fn cache(
    inputs: impl IntoIterator<Item = PlanarCurveInput<&'static str, Curve>>,
) -> PlanarArrangementCache<&'static str, Curve> {
    PlanarArrangementCache::build(inputs, PlanarArrangementOptions::default())
}

fn assert_rejected_pair_keeps_geometry_and_reports_unknown(
    actual: &super::PlanarArrangement<&'static str>,
    expected: &super::PlanarArrangement<&'static str>,
    expected_ranges: [(f32, f32); 2],
) {
    let mut geometry = actual.clone();
    let quality: Vec<_> = geometry
        .diagnostics
        .iter()
        .filter(|d| d.code == PlanarDiagnosticCode::IntersectionQuery)
        .collect();
    assert_eq!(quality.len(), 1);
    assert_eq!(
        quality[0].severity,
        super::PlanarDiagnosticSeverity::Warning
    );
    assert!(
        matches!(&quality[0].intersection_query,Some(Ok(ranges)) if !ranges.is_empty() && ranges[0].ranges==expected_ranges)
    );
    geometry
        .diagnostics
        .retain(|d| d.code != PlanarDiagnosticCode::IntersectionQuery);
    assert_eq!(&geometry, expected);
}

#[test]
fn pair_nan_inf_and_residual_candidates_match_cold_admission() {
    let valid = hit(0.5, 0.5);
    for invalid in invalid_hits(valid) {
        let mut expected_a = input("a", Shape::Horizontal);
        expected_a.curve.pair_hits.push(valid);
        let b = input("b", Shape::Vertical);
        let expected = cache([expected_a.clone(), b.clone()]);
        let mut poisoned_a = expected_a;
        poisoned_a.curve.pair_hits.push(invalid);
        let cold = cache([poisoned_a.clone(), b.clone()]);
        let mut incremental = cache([input("a", Shape::Horizontal), b]);
        incremental.update([PlanarCurveChange::Upsert(poisoned_a)]);

        assert_rejected_pair_keeps_geometry_and_reports_unknown(
            cold.arrangement(),
            expected.arrangement(),
            [(0., 1.); 2],
        );
        assert_eq!(incremental.arrangement(), cold.arrangement(), "{invalid:?}");
        // 独立几何答案：两正交线段在原点分成四条无向边、五个节点。
        assert_eq!(expected.arrangement().nodes.len(), 5);
        assert_eq!(expected.arrangement().half_edges.len(), 8);
        assert_eq!(
            expected
                .arrangement()
                .nodes
                .iter()
                .filter(|n| n.point == [0.0, 0.0])
                .count(),
            1
        );
    }
}

#[test]
fn self_nan_inf_and_residual_candidates_match_cold_admission() {
    // x=t²-1、y=t(t²-1) 在 t=-1、1 精确相交于原点。
    let valid = hit(-1.0, 1.0);
    for invalid in invalid_hits(valid) {
        let mut expected_input = input("self", Shape::SelfCrossing);
        expected_input.curve.self_hits.push(valid);
        let expected = cache([expected_input.clone()]);
        let mut poisoned = expected_input;
        poisoned.curve.self_hits.push(invalid);
        let cold = cache([poisoned.clone()]);
        let mut incremental = cache([input("self", Shape::SelfCrossing)]);
        incremental.update([PlanarCurveChange::Upsert(poisoned)]);

        assert_rejected_pair_keeps_geometry_and_reports_unknown(
            cold.arrangement(),
            expected.arrangement(),
            [(-2., 2.); 2],
        );
        assert_eq!(incremental.arrangement(), cold.arrangement(), "{invalid:?}");
        let diagnostic_count = incremental
            .arrangement()
            .diagnostics
            .iter()
            .filter(|d| d.code == PlanarDiagnosticCode::SelfIntersection)
            .count();
        assert_eq!(diagnostic_count, 1);
        assert!(
            incremental
                .arrangement()
                .nodes
                .iter()
                .all(|n| { n.point.iter().all(|value| value.is_finite()) })
        );
    }
}

#[test]
fn rejected_hits_do_not_connect_disjoint_curves_and_removal_clears_evidence() {
    let mut poisoned = input("a", Shape::Horizontal);
    poisoned.curve.pair_hits = invalid_hits(hit(0.5, 0.5));
    let b = input("b", Shape::Vertical);
    let mut incremental = cache([input("a", Shape::Horizontal), b.clone()]);
    incremental.update([PlanarCurveChange::Upsert(poisoned.clone())]);
    let clean = cache([input("a", Shape::Horizontal), b.clone()]);
    assert_rejected_pair_keeps_geometry_and_reports_unknown(
        incremental.arrangement(),
        clean.arrangement(),
        [(0., 1.); 2],
    );
    assert_eq!(incremental.component_count(), 2);
    assert_eq!(incremental.arrangement().half_edges.len(), 4);

    incremental.update([PlanarCurveChange::Remove("a")]);
    assert_eq!(incremental.arrangement(), cache([b.clone()]).arrangement());
    incremental.update([PlanarCurveChange::Upsert(poisoned)]);
    assert_rejected_pair_keeps_geometry_and_reports_unknown(
        incremental.arrangement(),
        clean.arrangement(),
        [(0., 1.); 2],
    );
    // 调用者取消改动时回放原来源；旧恶意证据不能留在缓存。
    incremental.update([PlanarCurveChange::Upsert(input("a", Shape::Horizontal))]);
    assert_eq!(incremental.arrangement(), clean.arrangement());
    let unchanged = incremental.arrangement().clone();
    let report = incremental.update([]);
    assert_eq!(report.changed_sources, 0);
    assert_eq!(incremental.arrangement(), &unchanged);
}

#[test]
fn valid_pair_after_rejection_is_not_lost_and_delete_then_restore_matches_cold() {
    let b = input("b", Shape::Vertical);
    let mut a = input("a", Shape::Horizontal);
    a.curve.pair_hits = invalid_hits(hit(0.5, 0.5));
    let mut incremental = cache([a.clone(), b.clone()]);
    a.curve.pair_hits = vec![hit(0.5, 0.5)];
    incremental.update([PlanarCurveChange::Upsert(a.clone())]);
    let expected = cache([a.clone(), b.clone()]);
    assert_eq!(incremental.arrangement(), expected.arrangement());
    assert_eq!(incremental.component_count(), 1);

    incremental.update([PlanarCurveChange::Remove("b")]);
    assert_eq!(incremental.arrangement(), cache([a]).arrangement());
    incremental.update([PlanarCurveChange::Upsert(b)]);
    assert_eq!(incremental.arrangement(), expected.arrangement());
}

#[test]
fn missing_second_parameter_is_a_typed_error_and_replacement_recovers() {
    let b = input("b", Shape::Vertical);
    let mut a = input("a", Shape::Horizontal);
    a.curve.pair_hits = vec![hit(0.5, 0.5)];
    a.curve.missing_t2 = true;
    let mut current = cache([a.clone(), b.clone()]);
    assert!(current.arrangement().diagnostics.iter().any(
        |d| d.intersection_query == Some(Err(rcmg_curve::CurveIntersectionError::InvalidInput))
    ));
    a.curve.missing_t2 = false;
    current.update([PlanarCurveChange::Upsert(a.clone())]);
    assert_eq!(current.arrangement(), cache([a, b]).arrangement());
    assert_eq!(current.arrangement().nodes.len(), 5);
}
