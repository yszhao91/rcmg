//! 原条目序号、极小合法区间与分区后的完整查询，采用独立闭区间扫描oracle。
use rcmg_scalar::Interval64;
use rcmg_spatial::IntervalTree;

#[test]
fn ordinals_preserve_author_order_and_are_not_sorted_ids() {
    let entries = [("z", 3.), ("a", -2.), ("m", 0.)];
    let tree =
        IntervalTree::build(entries.map(|(id, x)| (id, Interval64::point(x).unwrap()))).unwrap();
    for (index, (id, x)) in entries.into_iter().enumerate() {
        assert_eq!(
            tree.entry(index),
            Some((&id, Interval64::point(x).unwrap()))
        );
        assert_eq!(tree.interval(&id), Some(Interval64::point(x).unwrap()));
    }
    assert_eq!(tree.entry(3), None);
}

#[test]
fn subnormal_point_intervals_build_and_query_without_degenerate_recursion() {
    let tiny = f64::from_bits(1);
    let entries: Vec<_> = (0..128)
        .map(|i| (i, Interval64::point((i as f64 - 64.) * tiny).unwrap()))
        .collect();
    let tree = IntervalTree::build(entries.clone()).unwrap();
    for (_, query) in &entries {
        let expected: Vec<_> = entries
            .iter()
            .filter_map(|(id, range)| range.intersection(*query).map(|_| id))
            .collect();
        assert_eq!(tree.query_interval(*query), expected);
    }
    assert!(tree.node_count() <= entries.len());
}

#[test]
fn full_depth_and_both_branches_match_closed_interval_scan() {
    let entries: Vec<_> = (0..16_384)
        .map(|i| {
            (
                i,
                Interval64::new((i as f64) - 0.25, (i as f64) + 0.25).unwrap(),
            )
        })
        .collect();
    let tree = IntervalTree::build(entries.clone()).unwrap();
    for (lo, hi) in [(-1., 20_000.), (8000., 9000.), (13.25, 13.25), (-2., -1.)] {
        let query = Interval64::new(lo, hi).unwrap();
        let expected: Vec<_> = entries
            .iter()
            .filter_map(|(id, range)| range.intersection(query).map(|_| id))
            .collect();
        assert_eq!(tree.query_interval(query), expected);
    }
}
