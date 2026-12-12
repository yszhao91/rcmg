//! 原Cache更新/删除失效沿原Records；不持有跨修订借用，不另建事件缓存。
use super::*;
use crate::planar_arrangement::{
    PlanarCurveIntersection,
    intersections::{SplitOccurrence, apply},
};
use alloc::{vec, vec::Vec};

#[derive(Clone)]
struct AxisLine {
    horizontal: bool,
    x: f32,
}
impl PlanarArrangementCurve for AxisLine {
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        if self.horizontal {
            [t, 0.]
        } else {
            [self.x, t - 0.5]
        }
    }
    fn derivative(&self, _: f32) -> [f32; 2] {
        if self.horizontal { [1., 0.] } else { [0., 1.] }
    }
    fn intersections(
        &self,
        other: &Self,
        _: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        Ok(crate::planar_arrangement::query_fixture_report(
            (|| {
                if self.horizontal == other.horizontal {
                    return Vec::new();
                }
                let x = if self.horizontal { other.x } else { self.x };
                vec![PlanarCurveIntersection {
                    point: [x, 0.],
                    first_parameter: if self.horizontal { x } else { 0.5 },
                    second_parameter: if self.horizontal { 0.5 } else { x },
                    tangent: false,
                }]
            })(),
            self.parameter_range(),
            other.parameter_range(),
        ))
    }
}
fn input(id: u8, x: f32) -> PlanarCurveInput<u8, AxisLine> {
    PlanarCurveInput {
        source_id: id,
        curve: AxisLine {
            horizontal: id == 0,
            x,
        },
    }
}
fn projected(cache: &PlanarArrangementCache<u8, AxisLine>) -> Vec<(u8, f32)> {
    let inputs = snapshot(&cache.curves);
    let mut occurrences: Vec<Vec<SplitOccurrence<'_, u8>>> =
        (0..inputs.len()).map(|_| Vec::new()).collect();
    apply(&inputs, &cache.records, &mut occurrences, &mut Vec::new());
    inputs
        .iter()
        .zip(occurrences)
        .flat_map(|(source, ports)| {
            ports
                .into_iter()
                .map(move |port| (source.source_id, port.parameter_for(&source.source_id)))
        })
        .collect()
}

#[test]
fn cached_update_and_remove_rebuild_only_current_record_ports_and_match_fresh_default_graph() {
    let options = PlanarArrangementOptions::default();
    let mut cache =
        PlanarArrangementCache::build([input(0, 0.), input(1, 0.25), input(2, 0.75)], options);
    assert_eq!(
        projected(&cache),
        [(0, 0.25), (0, 0.75), (1, 0.5), (2, 0.5)]
    );
    let preserved = cache.records.pair_hits[&(0, 2)][0];
    let report = cache.update([PlanarCurveChange::Upsert(input(1, 0.5))]);
    assert_eq!(report.reused_pair_relations, 1);
    assert_eq!(cache.records.pair_hits[&(0, 2)][0], preserved);
    assert_eq!(projected(&cache), [(0, 0.5), (0, 0.75), (1, 0.5), (2, 0.5)]);
    let fresh =
        PlanarArrangementCache::build([input(0, 0.), input(1, 0.5), input(2, 0.75)], options);
    assert_eq!(
        cache.arrangement(),
        fresh.arrangement(),
        "原默认图结构与诊断不因关联载体而改动"
    );
    cache.update([PlanarCurveChange::Remove(1)]);
    assert!(
        !cache
            .records
            .pair_hits
            .keys()
            .any(|&(a, b)| a == 1 || b == 1)
    );
    assert_eq!(projected(&cache), [(0, 0.75), (2, 0.5)]);
    let fresh = PlanarArrangementCache::build([input(0, 0.), input(2, 0.75)], options);
    assert_eq!(cache.arrangement(), fresh.arrangement());
}

#[test]
fn nearby_distinct_cached_records_keep_independent_raw_ports_before_default_welding() {
    let cache = PlanarArrangementCache::build(
        [input(0, 0.), input(1, 0.25), input(2, 0.25_f32.next_up())],
        PlanarArrangementOptions::default(),
    );
    let ports = projected(&cache);
    assert_eq!(ports.len(), 4);
    assert_ne!(
        ports[0].1, ports[1].1,
        "即使默认图按tol焊接，原两个record端口仍不同"
    );
    assert_eq!(cache.records.pair_hits.len(), 2);
    // 这是记录关联保留；没有为不同record宣布完整的几何身份证书或微特征发布成功。
}
