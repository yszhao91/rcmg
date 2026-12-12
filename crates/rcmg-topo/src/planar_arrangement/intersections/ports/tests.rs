//! 只证原record/双侧关联保留，不把记录槽差异当几何同一性或分离证书。
use super::super::{PlanarIntersectionRecords, apply};
use super::*;
use crate::planar_arrangement::{PlanarArrangementCurve, PlanarCurveInput};
use alloc::{vec, vec::Vec};

#[derive(Clone)]
struct Curve {
    offset: f32,
}
impl PlanarArrangementCurve for Curve {
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        [self.offset + t, 0.]
    }
    fn derivative(&self, _: f32) -> [f32; 2] {
        [1., 0.]
    }
    fn intersections(
        &self,
        other_curve: &Self,
        _: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        Ok(crate::planar_arrangement::query_fixture_report(
            Vec::new(),
            self.parameter_range(),
            other_curve.parameter_range(),
        ))
    }
}
fn input(id: u8) -> PlanarCurveInput<u8, Curve> {
    PlanarCurveInput {
        source_id: id,
        curve: Curve { offset: 0. },
    }
}
fn hit(first: f32, second: f32) -> PlanarCurveIntersection {
    PlanarCurveIntersection {
        point: [first, 0.],
        first_parameter: first,
        second_parameter: second,
        tangent: false,
    }
}
fn empty<'a>(count: usize) -> Vec<Vec<SplitOccurrence<'a, u8>>> {
    (0..count).map(|_| Vec::new()).collect()
}

#[test]
fn one_record_keeps_both_sources_native_sides_when_input_order_is_reversed() {
    let mut records = PlanarIntersectionRecords::default();
    records.pair_hits.insert((1, 2), vec![hit(0.25, 0.75)]);
    let mut second = input(2);
    second.curve.offset = (-0.5_f32).next_up();
    let inputs = [second, input(1)];
    let mut ports = empty(inputs.len());
    let mut diagnostics = Vec::new();
    apply(&inputs, &records, &mut ports, &mut diagnostics);
    assert!(diagnostics.is_empty());
    assert_eq!(ports[0][0].parameter_for(&2), 0.75);
    assert_eq!(ports[1][0].parameter_for(&1), 0.25);
    let SplitOccurrence::Intersection {
        event: a,
        side: a_side,
    } = &ports[0][0]
    else {
        panic!()
    };
    let SplitOccurrence::Intersection {
        event: b,
        side: b_side,
    } = &ports[1][0]
    else {
        panic!()
    };
    assert_eq!((*a_side, *b_side), (1, 0));
    let first_sample = inputs[1].curve.point(0.25);
    let second_sample = inputs[0].curve.point(0.75);
    assert_eq!(second_sample[0], first_sample[0].next_up());
    assert_ne!(first_sample, second_sample, "两侧各自采样不承担事件身份");
    assert!(
        core::ptr::eq(a.hit(), b.hit()),
        "两个侧端口必须借同一条原hit，不是各自point(t)"
    );
    assert!(core::ptr::eq(a.hit(), &records.pair_hits[&(1, 2)][0]));
    assert_eq!((*a.source(0), *a.source(1)), (1, 2));
}

#[test]
fn equal_and_near_representative_parameters_do_not_destroy_record_occurrences() {
    let mut records = PlanarIntersectionRecords::default();
    records
        .pair_hits
        .insert((1, 2), vec![hit(0.25, 0.5), hit(0.25, 0.5)]);
    records
        .pair_hits
        .insert((1, 3), vec![hit(0.25_f32.next_up(), 0.5)]);
    let inputs = [input(1), input(2), input(3)];
    let mut ports = empty(3);
    apply(&inputs, &records, &mut ports, &mut Vec::new());
    let mut representatives = ports[0]
        .iter()
        .map(|p| p.parameter_for(&1))
        .collect::<Vec<_>>();
    representatives.sort_by(f32::total_cmp);
    representatives.dedup_by(|a, b| (*a - *b).abs() <= 1e-7);
    assert_eq!(representatives.len(), 1, "仅原默认代表参数视图去重");
    assert_eq!(ports.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2, 1]);
    let hits = ports[0]
        .iter()
        .map(|p| match p {
            SplitOccurrence::Intersection { event, .. } => event.hit(),
            _ => panic!(),
        })
        .collect::<Vec<_>>();
    assert!(!core::ptr::eq(hits[0], hits[1]));
    assert!(!core::ptr::eq(hits[1], hits[2]));
    assert!(hits[0].point != hits[2].point);
    // 同点多record尚无等价证书；本片保全部出现，不据equal/near参数连接或删掉事件。
    assert_eq!(ports[0].len(), 3);
}

#[test]
fn self_record_retains_two_distinct_occurrences_and_original_diagnostic() {
    let mut records = PlanarIntersectionRecords::default();
    records.self_hits.insert(7, vec![hit(0.25, 0.75)]);
    let mut ports = empty(1);
    let mut diagnostics = Vec::new();
    apply(&[input(7)], &records, &mut ports, &mut diagnostics);
    assert_eq!(
        ports[0]
            .iter()
            .map(|p| p.parameter_for(&7))
            .collect::<Vec<_>>(),
        [0.25, 0.75]
    );
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].code,
        crate::planar_arrangement::PlanarDiagnosticCode::SelfIntersection
    );
}
