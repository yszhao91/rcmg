//! 独立输入段身份oracle；桥接复用payload不能把桥误标为边界。
use super::*;
use alloc::{collections::BTreeMap, vec};

fn ring(points: &[[f64; 2]], base: usize) -> Vec<PlanarPolygonVertex<usize>> {
    points
        .iter()
        .enumerate()
        .map(|(i, &point)| PlanarPolygonVertex {
            point,
            payload: base + i,
        })
        .collect()
}
fn options() -> PolygonTriangulationOptions {
    PolygonTriangulationOptions {
        distance_tolerance: 1e-9,
    }
}

#[test]
fn boundary_provenance_omits_diagonal_and_preserves_original_payload_order() {
    let outer = ring(&[[0., 0.], [2., 0.], [2., 1.], [0., 1.]], 0);
    let tagged = triangulate_planar_polygon_with_provenance(&outer, &[], options()).unwrap();
    let plain = super::super::triangulate_planar_polygon(&outer, &[], options()).unwrap();
    assert_eq!(tagged.iter().map(|t| t.corners).collect::<Vec<_>>(), plain);
    let mut boundary = BTreeMap::new();
    let mut internal = 0;
    for t in tagged {
        for (i, side) in t.sides.into_iter().enumerate() {
            let pair = [t.corners[(i + 1) % 3], t.corners[(i + 2) % 3]];
            if let Some(side) = side {
                let mut expected = [side.segment, (side.segment + 1) % 4];
                if side.reversed {
                    expected.swap(0, 1);
                }
                assert_eq!(pair, expected);
                assert_eq!(side.ring, 0);
                *boundary.entry(side.segment).or_insert(0) += 1;
            } else {
                internal += 1;
            }
        }
    }
    assert_eq!(
        boundary,
        [(0, 1), (1, 1), (2, 1), (3, 1)].into_iter().collect()
    );
    assert_eq!(internal, 2);
}

#[test]
fn boundary_provenance_keeps_hole_ids_through_sorting_winding_and_bridge_duplication() {
    let outer = ring(&[[0., 0.], [0., 6.], [6., 6.], [6., 0.]], 10);
    let left = ring(&[[1., 1.], [2., 1.], [2., 2.], [1., 2.]], 20);
    let right = ring(&[[4., 3.], [5., 3.], [5., 4.], [4., 4.]], 30);
    let holes = vec![left, right];
    let tagged = triangulate_planar_polygon_with_provenance(&outer, &holes, options()).unwrap();
    let plain = super::super::triangulate_planar_polygon(&outer, &holes, options()).unwrap();
    assert_eq!(tagged.iter().map(|t| t.corners).collect::<Vec<_>>(), plain);
    let mut counts = BTreeMap::new();
    let mut cross_ring_sides = 0;
    for t in tagged {
        for (i, side) in t.sides.into_iter().enumerate() {
            let pair = [t.corners[(i + 1) % 3], t.corners[(i + 2) % 3]];
            if let Some(side) = side {
                let base = [10, 20, 30][side.ring];
                let mut expected = [base + side.segment, base + (side.segment + 1) % 4];
                if side.reversed {
                    expected.swap(0, 1);
                }
                assert_eq!(pair, expected, "原孔序不能被rightmost排序重编号");
                *counts.entry((side.ring, side.segment)).or_insert(0) += 1;
            } else {
                let bucket = |p| {
                    if p < 20 {
                        0
                    } else if p < 30 {
                        1
                    } else {
                        2
                    }
                };
                if bucket(pair[0]) != bucket(pair[1]) {
                    cross_ring_sides += 1;
                } else {
                    // 同环内部对角的端点绝不是原四边形相邻点。
                    assert_eq!(pair[0].abs_diff(pair[1]), 2);
                }
            }
        }
    }
    assert_eq!(counts.len(), 12);
    assert!(counts.values().all(|&n| n == 1));
    assert!(
        cross_ring_sides >= 4,
        "两个孔必须有真实跨环桥侧，且全部无轮廓身份"
    );
}

#[test]
fn boundary_provenance_keeps_original_failure_and_propagates_work_stop() {
    let invalid = ring(&[[0., 0.], [0., 0.], [1., 1.]], 0);
    assert_eq!(
        triangulate_planar_polygon_with_provenance(&invalid, &[], options()).unwrap_err(),
        super::super::triangulate_planar_polygon(&invalid, &[], options()).unwrap_err()
    );
    let outer = ring(&[[0., 0.], [1., 0.], [1., 1.], [0., 1.]], 0);
    let mut visits = 0;
    let error =
        triangulate_planar_polygon_with_provenance_and_work(&outer, &[], options(), &mut |_| {
            visits += 1;
            if visits == 2 { Err("stop") } else { Ok(()) }
        })
        .unwrap_err();
    assert_eq!(visits, 2);
    assert_eq!(error, PolygonWorkError::Stopped("stop"));
}
