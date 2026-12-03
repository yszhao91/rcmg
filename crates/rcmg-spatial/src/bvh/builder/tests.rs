//! 公共SAH构建退化回归：完整工作量、结构深度与独立全扫，不用耗时阈值自证。
use super::*;
use crate::BVH;
use crate::query_work::{SpatialQueryBudget, SpatialQueryWorkError};
use alloc::vec;
use rcmg_core::XYZ;

fn levels(n: usize) -> usize {
    (usize::BITS - (n.max(1) - 1).leading_zeros()) as usize
}

fn tree_contract(tree: &BVH, boxes: &[AABB], leaf_size: usize) -> usize {
    assert_eq!(tree.primitive_count(), boxes.len());
    if boxes.is_empty() {
        assert_eq!(tree.node_count(), 0);
        return 0;
    }
    let mut seen = vec![0usize; boxes.len()];
    let mut stack = vec![(0, 0)];
    let mut maximum = 0;
    while let Some((id, depth)) = stack.pop() {
        maximum = maximum.max(depth);
        match &tree.nodes()[id] {
            BVHNode::Leaf {
                aabb,
                primitive_indices,
            } => {
                assert!(!primitive_indices.is_empty() && primitive_indices.len() <= leaf_size);
                let mut expected = AABB::EMPTY;
                for &primitive in primitive_indices {
                    seen[primitive] += 1;
                    expected = expected.union(&boxes[primitive]);
                }
                assert_eq!(*aabb, expected);
            }
            BVHNode::Internal { aabb, left, right } => {
                assert!(*left > id && *right > id && left != right);
                assert_eq!(
                    *aabb,
                    tree.nodes()[*left]
                        .aabb()
                        .union(tree.nodes()[*right].aabb())
                );
                stack.push((*left, depth + 1));
                stack.push((*right, depth + 1));
            }
        }
    }
    assert!(seen.iter().all(|n| *n == 1));
    maximum
}

fn line_boxes(n: usize, length: f32) -> Vec<AABB> {
    (0..n)
        .map(|id| {
            let x = id as f32 * 4.;
            AABB::new(XYZ::new(x, 0., 0.), XYZ::new(x + length, 0., 0.))
        })
        .collect()
}

// BVH只返回命中叶的宽相候选；独立逐轴闭区间细判不调用被测AABB::intersects。
fn closed_overlap(a: &AABB, b: &AABB) -> bool {
    [
        (a.min.x, a.max.x, b.min.x, b.max.x),
        (a.min.y, a.max.y, b.min.y, b.max.y),
        (a.min.z, a.max.z, b.min.z, b.max.z),
    ]
    .into_iter()
    .all(|(a0, a1, b0, b1)| a0 <= b1 && a1 >= b0)
}
fn exact_hits(mut candidates: Vec<usize>, boxes: &[AABB], query: &AABB) -> Vec<usize> {
    candidates.sort_unstable();
    assert!(candidates.iter().all(|id| *id < boxes.len()));
    assert!(candidates.windows(2).all(|pair| pair[0] != pair[1]));
    let actual = candidates
        .into_iter()
        .filter(|id| closed_overlap(&boxes[*id], query))
        .collect::<Vec<_>>();
    let expected = boxes
        .iter()
        .enumerate()
        .filter_map(|(id, bounds)| closed_overlap(bounds, query).then_some(id))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "叶宽相候选必须覆盖独立全扫的全部真实交集");
    actual
}

#[test]
fn sah_20000_degenerate_points_and_lines_are_balanced_without_losing_query_identity() {
    for length in [0., 1.] {
        let boxes = line_boxes(20_000, length);
        let tree = BVH::build(&boxes);
        assert!(tree_contract(&tree, &boxes, 4) <= levels(boxes.len()));
        let query = AABB::new(XYZ::ZERO, XYZ::new(1., 0., 0.));
        let mut budget = SpatialQueryBudget::new(512, 64);
        let candidates = tree
            .query_intersections_budgeted(&query, &mut budget)
            .unwrap();
        assert_eq!(exact_hits(candidates, &boxes, &query), vec![0]);
        assert!(budget.nodes_used() < 512 && budget.candidates_used() <= 4);
        assert_eq!(boxes, line_boxes(20_000, length));
    }
}

#[test]
fn sah_identical_centroids_keep_bounded_leaves_and_candidate_exhaustion() {
    for bound in [
        AABB::new(XYZ::ZERO, XYZ::ZERO),
        AABB::new(-XYZ::ONE, XYZ::ONE),
    ] {
        let boxes = vec![bound; 20_000];
        let tree = BVH::build(&boxes);
        assert!(tree_contract(&tree, &boxes, 4) <= levels(boxes.len()));
        assert!(matches!(
            tree.query_intersections_budgeted(&bound, &mut SpatialQueryBudget::new(512, 64)),
            Err(SpatialQueryWorkError::Limit { .. })
        ));
    }
}

#[test]
fn positive_sah_partition_keeps_original_cost_axis_and_index_tie_policy() {
    let boxes = (0..19)
        .map(|i| {
            let p = XYZ::new((i % 4) as f32, ((i / 4) % 3) as f32, (i / 12) as f32);
            AABB::new(p, p + XYZ::new(0.25, 0.5, 0.75))
        })
        .collect::<Vec<_>>();
    let mut expected: Option<(f32, usize, usize, Vec<usize>)> = None;
    for axis in 0..3 {
        let mut order = (0..boxes.len()).collect::<Vec<_>>();
        order.sort_by(|a, b| {
            let center = |i: usize| {
                let b = boxes[i];
                [
                    (b.min.x + b.max.x) * 0.5,
                    (b.min.y + b.max.y) * 0.5,
                    (b.min.z + b.max.z) * 0.5,
                ][axis]
            };
            center(*a).total_cmp(&center(*b)).then(a.cmp(b))
        });
        for split in 1..order.len() {
            // 独立逐半区重建bounds，不调用被测suffix扫描或sah分割。
            let left = order[..split]
                .iter()
                .fold(AABB::EMPTY, |b, i| b.union(&boxes[*i]));
            let right = order[split..]
                .iter()
                .fold(AABB::EMPTY, |b, i| b.union(&boxes[*i]));
            let cost = left.surface_area() * split as f32
                + right.surface_area() * (order.len() - split) as f32;
            if expected.as_ref().is_none_or(|old| {
                cost.total_cmp(&old.0).is_lt() || (cost == old.0 && (axis, split) < (old.1, old.2))
            }) {
                expected = Some((cost, axis, split, order.clone()));
            }
        }
    }
    let (cost, _, split, order) = expected.unwrap();
    let all = boxes.iter().fold(AABB::EMPTY, |b, p| b.union(p));
    assert!(cost < all.surface_area() * boxes.len() as f32);
    let mut actual = (0..boxes.len()).collect::<Vec<_>>();
    assert_eq!(sah_partition(&boxes, &mut actual, &all), split);
    assert_eq!(actual, order);
}

#[test]
fn exhausted_sah_depth_uses_original_median_and_all_queries_match_full_scan() {
    let boxes = (0..257)
        .map(|i| {
            let x = if i == 256 { 1e8 } else { i as f32 * 0.25 };
            AABB::new(XYZ::new(x, 0., 0.), XYZ::new(x + 1., 1., 1.))
        })
        .collect::<Vec<_>>();
    let mut indices = (0..boxes.len()).collect::<Vec<_>>();
    let mut nodes = Vec::new();
    let options = BvhBuildOptions::default();
    build_recursive(&boxes, &mut indices, options, 0, &mut nodes);
    let expected = build_top_down(
        &boxes,
        BvhBuildOptions {
            strategy: BvhBuildStrategy::Median,
            ..options
        },
    );
    assert_eq!(alloc::format!("{nodes:?}"), alloc::format!("{expected:?}"));
    let tree = BVH::build(&boxes);
    assert!(tree_contract(&tree, &boxes, 4) <= 3 * levels(boxes.len()));
    for x in [0., 4., 63., 1e8, -10.] {
        let q = AABB::new(XYZ::new(x, -1., -1.), XYZ::new(x + 1., 2., 2.));
        let expected = boxes
            .iter()
            .enumerate()
            .filter_map(|(i, b)| closed_overlap(b, &q).then_some(i))
            .collect::<Vec<_>>();
        let actual = exact_hits(tree.query_intersections(&q), &boxes, &q);
        assert_eq!(actual, expected);
    }
}

#[test]
fn overflowing_finite_sah_cost_preserves_all_primitives_and_legacy_invalid_admission() {
    let bounds = AABB::new(XYZ::new(-1e30, -1e30, -1e30), XYZ::new(1e30, 1e30, 1e30));
    let boxes = vec![bounds; 65];
    let tree = BVH::build(&boxes);
    assert!(tree_contract(&tree, &boxes, 4) <= levels(boxes.len()));
    let invalid = AABB::new(XYZ::new(f32::NAN, 0., 0.), XYZ::ZERO);
    let tree = BVH::build(&[bounds, invalid]);
    assert_eq!(
        tree.query_intersections_budgeted(&bounds, &mut SpatialQueryBudget::new(100, 100)),
        Err(SpatialQueryWorkError::InvalidBounds)
    );
}
