//! 候选次序使用独立解析距离；停止点与非资格账本单列验证。
use super::*;
use alloc::{vec, vec::Vec};

fn vertices(points: &[[f64; 2]]) -> Vec<PlanarPolygonVertex<usize>> {
    points
        .iter()
        .copied()
        .enumerate()
        .map(|(payload, point)| PlanarPolygonVertex { point, payload })
        .collect()
}

#[test]
fn finite_extremes_keep_distance_order_and_duplicate_occurrences() {
    let maximum = f64::from(f32::MAX);
    let minimum = f64::from(f32::from_bits(1));
    let outer = vertices(&[
        [maximum, 0.],
        [-maximum, 0.],
        [minimum, 0.],
        [0., 0.],
        [minimum, 0.],
    ]);
    let before = outer.clone();
    let mut candidates =
        Candidates::new(&outer, [0., 0.], true, &mut |_| Ok::<(), ()>(())).unwrap();
    let mut actual = Vec::new();
    while let Some(index) = candidates.next(&mut |_| Ok::<(), ()>(())).unwrap() {
        actual.push(index);
    }
    // 0、最小正距离的两个来源、正负最大距离；同距严格保原 occurrence。
    assert_eq!(actual, vec![3, 2, 4, 0, 1]);
    assert_eq!(outer, before);
}

#[test]
fn unqualified_candidates_preserve_original_sequence_without_extra_work() {
    let outer = vertices(&[[0.1, 0.], [1e300, 1e-300], [0., 0.]]);
    let mut charged = Vec::new();
    let mut work = |amount| {
        charged.push(amount);
        Ok::<(), ()>(())
    };
    let mut candidates = Candidates::new(&outer, [0., 0.], false, &mut work).unwrap();
    for expected in [Some(0), Some(1), Some(2), None] {
        assert_eq!(candidates.next(&mut work).unwrap(), expected);
    }
    assert!(charged.is_empty());
}

#[test]
fn denied_allocation_distance_and_heap_batches_propagate_stop() {
    let outer = vertices(&[[3., 0.], [1., 0.], [2., 0.]]);
    let before = outer.clone();
    // 分配前、首距离前、首堆调整前及后续距离前分别拒绝。
    for stop_at in 1..=4 {
        let mut calls = 0;
        let result = Candidates::new(&outer, [0., 0.], true, &mut |_| {
            calls += 1;
            if calls == stop_at {
                Err("candidate stopped")
            } else {
                Ok(())
            }
        });
        assert!(matches!(
            result,
            Err(PolygonWorkError::Stopped("candidate stopped"))
        ));
        assert_eq!(calls, stop_at);
        assert_eq!(outer, before);
    }
}

#[test]
fn denied_pop_does_not_consume_nearest_occurrence() {
    let outer = vertices(&[[3., 0.], [1., 0.], [2., 0.]]);
    let mut candidates =
        Candidates::new(&outer, [0., 0.], true, &mut |_| Ok::<(), &str>(())).unwrap();
    assert_eq!(
        candidates.next(&mut |_| Err("pop stopped")),
        Err(PolygonWorkError::Stopped("pop stopped"))
    );
    assert_eq!(
        candidates.next(&mut |_| Ok::<(), &str>(())).unwrap(),
        Some(1)
    );
}
