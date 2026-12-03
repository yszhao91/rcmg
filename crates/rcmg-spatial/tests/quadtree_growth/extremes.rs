//! 极值与退化范围：有限域中不丢条目，也不因无进展细分递归耗尽。

use super::*;

#[test]
fn balanced_root_keeps_original_endpoints_across_extreme_exponent_gaps() {
    let tiny = f32::from_bits(1);
    let cases = [
        (-tiny, f32::MAX, 0.0, 1.0),
        (-f32::MAX, tiny, -1.0, 0.0),
        (-tiny, f32::MAX, -f32::MAX, tiny),
        (-f32::MAX, f32::MAX, -tiny, tiny),
    ];
    for (left, right, bottom, top) in cases {
        let source = Box2::new(Point2::new(left, bottom), Point2::new(right, top));
        let mut index = QuadtreeIndex::new_covering(source, QuadtreeOptions::default()).unwrap();
        assert!(index.root_bounds().contains_box(&source), "{source:?}");
        // 验证公开构造合同，而非复写中心/边长公式；两端都必须能登记和查回。
        for (id, point) in [source.min, source.max].into_iter().enumerate() {
            index.insert(id, Box2::new(point, point)).unwrap();
            assert_eq!(index.locate_point_2d(point), vec![&id]);
        }
    }
}

#[test]
fn zero_extent_subnormal_and_finite_extremes_cover_without_losing_points() {
    let tiny = f32::from_bits(1);
    let mut index = QuadtreeIndex::new(
        bounds(0.0, 0.0),
        QuadtreeOptions {
            max_entries: 2,
            max_depth: u16::MAX,
            looseness: 1.25,
        },
    )
    .unwrap();
    for id in 0..16 {
        index.insert(id, bounds(0.0, 0.0)).unwrap();
    }
    index.cover_root(bounds(tiny, tiny * 2.0)).unwrap();
    index.insert(16, bounds(tiny, tiny)).unwrap();
    assert_eq!(index.query_point(Point2::new(tiny, tiny)), vec![&16]);
    assert_eq!(index.query_point(Point2::new(0.0, 0.0)).len(), 16);
    index.cover_root(bounds(-f32::MAX, f32::MAX)).unwrap();
    assert_eq!(index.root_bounds(), bounds(-f32::MAX, f32::MAX));
    for id in 17..49 {
        index.insert(id, bounds(f32::MAX, f32::MAX)).unwrap();
    }
    for id in 49..81 {
        index.insert(id, bounds(-f32::MAX, -f32::MAX)).unwrap();
    }
    assert_eq!(index.query_point(Point2::new(f32::MAX, f32::MAX)).len(), 32);
    assert_eq!(
        index.query_point(Point2::new(-f32::MAX, -f32::MAX)).len(),
        32
    );
    assert_eq!(index.query_box(&bounds(-f32::MAX, f32::MAX)).len(), 81);
    index.rebuild_root(bounds(-f32::MAX, f32::MAX)).unwrap();
    assert_eq!(index.query_box(&bounds(-f32::MAX, f32::MAX)).len(), 81);
}

#[test]
fn high_magnitude_point_roots_and_maximum_looseness_keep_finite_queries_correct() {
    for value in [f32::MAX, -f32::MAX, 1.0e30, -1.0e30] {
        let root = bounds(value, value);
        let mut index = QuadtreeIndex::new(
            root,
            QuadtreeOptions {
                looseness: f32::MAX,
                ..Default::default()
            },
        )
        .unwrap();
        index.insert(1, root).unwrap();
        assert_eq!(index.locate_point_2d(Point2::new(value, value)), vec![&1]);
        index.cover_root(bounds(-f32::MAX, f32::MAX)).unwrap();
        assert_eq!(index.locate_point_2d(Point2::new(value, value)), vec![&1]);
        index.insert(2, bounds(0.0, 0.0)).unwrap();
        assert_eq!(index.locate_point_2d(Point2::new(0.0, 0.0)), vec![&2]);
    }
}

#[test]
fn a_saturated_axis_does_not_block_growth_in_the_other_axis() {
    let root = Box2::new(Point2::new(-f32::MAX, 0.0), Point2::new(f32::MAX, 0.0));
    let mut index = QuadtreeIndex::new(root, QuadtreeOptions::default()).unwrap();
    index.insert(1, bounds(0.0, 0.0)).unwrap();
    let point = Point2::new(0.0, 1.0e30);
    let item = Box2::new(point, point);
    index.cover_root(item).unwrap();
    index.insert(2, item).unwrap();
    assert_eq!(index.locate_point_2d(Point2::new(0.0, 0.0)), vec![&1]);
    assert_eq!(index.locate_point_2d(point), vec![&2]);
}
