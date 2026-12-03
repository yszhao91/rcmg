//! 独立连接合同：真实公开Cache消费，简例不替代完整17V源/面积/UI后续门。
use super::adapter::*;
use crate::planar_arrangement::*;

#[test]
fn one_record_connects_real_line_samples_differing_one_ulp() {
    let rows = vec![
        input(0, [[-1., -2.], [1., -1.]]),
        input(1, [[-1., 0.], [1., -2.]]),
    ];
    let t = 2. / 3.;
    let samples: Vec<_> = rows
        .iter()
        .map(|r| r.curve.point(t).map(f32::to_bits))
        .collect();
    assert_eq!(samples[0], [1051372204, 3215633066]);
    assert_eq!(samples[1], [1051372204, 3215633067]);
    let cache = cache(rows);
    let graph = cache.arrangement();
    no_errors(graph);
    assert_eq!((graph.nodes.len(), graph.half_edges.len()), (5, 8));
    let at = graph
        .nodes
        .iter()
        .position(|n| n.outgoing.len() == 4)
        .unwrap();
    assert_eq!(
        graph.nodes[at].point.map(f32::to_bits),
        [1051372203, 3215633067]
    );
    assert_eq!(
        graph
            .half_edges
            .iter()
            .filter(|h| h.origin == at || h.target == at)
            .count(),
        8
    );
}

#[test]
fn three_pair_records_connect_through_equal_exact_shared_source_parameters() {
    let rows = vec![
        input(0, [[-1., 0.], [1., 0.]]),
        input(1, [[0., -1.], [0., 1.]]),
        input(2, [[-2., -2.], [2., 2.]]),
    ];
    let reversed = rows
        .iter()
        .cloned()
        .map(|mut r| {
            r.curve.points.reverse();
            r
        })
        .collect();
    for order in [rows.clone(), reversed, rows.into_iter().rev().collect()] {
        let cache = cache(order);
        let graph = cache.arrangement();
        no_errors(graph);
        assert_eq!(
            (
                graph.nodes.len(),
                graph.half_edges.len(),
                cache.component_count()
            ),
            (7, 12, 1)
        );
        let middle: Vec<_> = graph.nodes.iter().filter(|n| n.point == [0., 0.]).collect();
        assert_eq!(middle.len(), 1);
        assert_eq!(middle[0].outgoing.len(), 6);
    }
}

#[test]
fn near_distinct_events_keep_their_positive_short_interval_and_microcycle() {
    let d = 2_f32.powi(-20);
    let cache = cache(vec![
        input(0, [[-1., 0.], [1., 0.]]),
        input(1, [[d, -1.], [d, 1.]]),
        input(2, [[-1., -1.], [1., 1.]]),
    ]);
    let graph = cache.arrangement();
    no_errors(graph);
    assert_eq!(
        (graph.nodes.len(), graph.half_edges.len(), graph.faces.len()),
        (9, 18, 1)
    );
    for p in [[0., 0.], [d, 0.], [d, d]] {
        assert_eq!(graph.nodes.iter().filter(|n| n.point == p).count(), 1);
    }
    // 独立Fraction面积delta²/2，不能以minimum_cycle_area/tol²静默吞掉。
    assert_eq!(graph.faces[0].signed_area, 2_f32.powi(-41));
}

#[test]
fn different_exact_events_same_rn_and_near_endpoint_rn_explicitly_reject() {
    let collision = vec![
        input(0, [[-1., 0.], [1., 0.]]),
        input(1, [[0., -1.], [0., 1.]]),
        input(2, [[2_f32.powi(-26), -1.], [2_f32.powi(-26), 1.]]),
    ];
    rejected(cache(collision).arrangement());
    let mut zero = input(0, [[0., 0.], [1., 0.]]);
    zero.curve.keys = [Some(7), Some(8)];
    let tiny = f32::from_bits(1);
    // 原Fraction真内部2^-150/1-2^-25，分别RN为0/1，不能冒领旧端点。
    rejected(cache(vec![zero.clone(), input(1, [[0., -1.], [tiny, 1.]])]).arrangement());
    rejected(
        cache(vec![
            zero,
            input(1, [[1., -1.], [1. - 2_f32.powi(-24), 1.]]),
        ])
        .arrangement(),
    );
}

#[test]
fn old_endpoint_keys_are_certificates_and_conflicts_reject() {
    let mut a = input(0, [[-1., 0.], [0., 0.]]);
    let mut b = input(1, [[0., 0.], [0., 1.]]);
    a.curve.keys[1] = Some(7);
    b.curve.keys[0] = Some(7);
    let good = cache(vec![a.clone(), b.clone()]);
    no_errors(good.arrangement());
    assert_eq!(good.arrangement().nodes.len(), 3);
    b.curve.keys[0] = Some(8);
    rejected(cache(vec![a.clone(), b.clone()]).arrangement());
    b.curve.keys[0] = Some(7);
    b.curve.points[0][0] = f32::from_bits(1);
    rejected(cache(vec![a.clone(), b.clone()]).arrangement());
    b.curve.points[0] = [-0., -0.];
    let original_bits = b.curve.points[0].map(f32::to_bits);
    no_errors(cache(vec![a, b.clone()]).arrangement());
    assert_eq!(b.curve.points[0].map(f32::to_bits), original_bits);
    // 两个无Key的交叉先建立共同事件组；后来的旧Key端口必须保其作者-0位型，
    // 不能由公共DSU按size选择的结构root决定几何metadata。
    let mut old = input(2, [[-0., -0.], [1., 1.]]);
    old.curve.keys[0] = Some(7);
    let later_key = cache(vec![
        input(0, [[-1., 0.], [1., 0.]]),
        input(1, [[0., -1.], [0., 1.]]),
        old,
    ]);
    no_errors(later_key.arrangement());
    let middle: Vec<_> = later_key
        .arrangement()
        .nodes
        .iter()
        .filter(|n| n.point == [0., 0.])
        .collect();
    assert_eq!(middle.len(), 1);
    assert_eq!(middle[0].outgoing.len(), 5);
    assert_eq!(middle[0].point.map(f32::to_bits), [0x80000000, 0x80000000]);
}

#[test]
fn certified_cache_upsert_remove_matches_fresh_and_capacity_rejects() {
    let mut rows = vec![
        input(0, [[-1., 0.], [1., 0.]]),
        input(1, [[0., -1.], [0., 1.]]),
    ];
    let mut cached = cache(rows.clone());
    rows[1].curve.points = [[0.25, -1.], [0.25, 1.]];
    cached.update([PlanarCurveChange::Upsert(rows[1].clone())]);
    assert_eq!(cached.arrangement(), cache(rows.clone()).arrangement());
    assert!(
        !cached
            .arrangement()
            .nodes
            .iter()
            .any(|n| n.point == [0., 0.])
    );
    cached.update([PlanarCurveChange::Remove(1)]);
    rows.pop();
    assert_eq!(cached.arrangement(), cache(rows.clone()).arrangement());
    no_errors(cached.arrangement());
    let denied =
        PlanarArrangementCache::build_with_connections(rows, Default::default(), Policy(1));
    rejected(denied.arrangement());
}
