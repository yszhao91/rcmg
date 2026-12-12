//! 来源端口出现与稀疏canonical存储分账；修正旧merge错误的half单位，额度不变。
use super::*;

#[test]
fn one_pair_keeps_two_separate_endpoint_records_with_their_exact_source_ports() {
    let rows = rows();
    let records =
        crate::planar_arrangement::intersections::collect_with_connections(&rows, 1e-5, &Policy(8));
    assert!(records.uncertified.is_empty());
    assert_eq!(records.pair_hits.len(), 1);
    let hits = &records.pair_hits[&(10, 20)];
    assert_eq!(hits.len(), 2);
    assert_eq!([hits[0].point, hits[1].point], [[1., 0.], [2., 0.]]);
    assert_eq!(
        [hits[0].first_parameter, hits[1].first_parameter],
        [0.5, 1.]
    );
    assert_eq!(
        [hits[0].second_parameter, hits[1].second_parameter],
        [0., 0.5]
    );
    assert!(records.line_evidence.is_empty());
    let ends = &records.overlap_evidence[&(10, 20)];
    assert!(
        ends[0].parameters[0]
            .compare(&ends[1].parameters[0])
            .is_lt()
    );
    assert!(
        ends[0].parameters[1]
            .compare(&ends[1].parameters[1])
            .is_lt()
    );
    assert!(core::ptr::eq(
        records.evidence(&(10, 20), 0).unwrap(),
        &ends[0]
    ));
    assert!(core::ptr::eq(
        records.evidence(&(10, 20), 1).unwrap(),
        &ends[1]
    ));
    assert!(records.evidence(&(10, 20), 2).is_none());
}

#[test]
fn real_overlap_ports_are_charged_and_recover_after_invalidated_pair_removed() {
    let good =
        PlanarArrangementCache::build_with_connections(rows(), Default::default(), Policy(8));
    no_errors(good.arrangement());
    // 2N + 2*2 endpoints = 8。原Point上界早门6可过，但7仍不能写双端关系。
    let mut denied =
        PlanarArrangementCache::build_with_connections(rows(), Default::default(), Policy(7));
    rejected(denied.arrangement());
    denied.update([PlanarCurveChange::Remove(20)]);
    no_errors(denied.arrangement());
    assert_eq!(
        (
            denied.arrangement().nodes.len(),
            denied.arrangement().half_edges.len()
        ),
        (2, 2)
    );
    assert!(denied.arrangement().shared_source_spans.is_empty());
}

#[test]
fn source_port_unit_is_not_directed_half_count_and_metric_overlap_rejection_remains() {
    let points = vec![
        input(10, [[0., 0.], [2., 0.]]),
        input(20, [[1., -1.], [1., 1.]]),
    ];
    let denied = PlanarArrangementCache::build_with_connections(
        points.clone(),
        Default::default(),
        Policy(5),
    );
    rejected(denied.arrangement());
    let good =
        PlanarArrangementCache::build_with_connections(points, Default::default(), Policy(6));
    no_errors(good.arrangement());
    assert_eq!(
        good.arrangement().half_edges.len(),
        8,
        "不能把8个有向half重新算成6个source ports"
    );
    assert!(good.arrangement().shared_source_spans.is_empty());
    // Metric使用真正默认曲线，保持旧CurveOverlap拒绝；不能借认证策略暗改Arc/任意曲线。
    #[derive(Clone)]
    struct MetricLine;
    impl PlanarArrangementCurve for MetricLine {
        fn parameter_range(&self) -> (f32, f32) {
            (0., 1.)
        }
        fn point(&self, t: f32) -> [f32; 2] {
            [t, 0.]
        }
        fn derivative(&self, _: f32) -> [f32; 2] {
            [1., 0.]
        }
        fn intersections(
            &self,
            other_curve: &Self,
            _: f32,
        ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError>
        {
            Ok(crate::planar_arrangement::query_fixture_report(
                vec![],
                self.parameter_range(),
                other_curve.parameter_range(),
            ))
        }
        fn overlaps(&self, _: &Self, _: f32) -> bool {
            true
        }
    }
    let graph = build_planar_arrangement(
        &[
            PlanarCurveInput {
                source_id: 10,
                curve: MetricLine,
            },
            PlanarCurveInput {
                source_id: 20,
                curve: MetricLine,
            },
        ],
        Default::default(),
    );
    assert!(
        graph
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::CurveOverlap)
    );
    assert!(graph.shared_source_spans.is_empty());
}
