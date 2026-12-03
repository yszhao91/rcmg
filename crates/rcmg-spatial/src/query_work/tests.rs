//! 独立条目AABB枚举核对保守覆盖；旧API只作兼容控制，不充当几何oracle。
use super::*;
use crate::{
    AABB, AdaptiveBoundsError, AdaptiveBoundsIndex, AdaptiveBoundsOptions, BVH, BvhBuildOptions,
    BvhIndex, SpatialMutationPattern, SpatialOptimizationPriority, SpatialWorkloadProfile,
};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
fn entries(n: usize) -> Vec<(usize, AABB)> {
    (0..n)
        .map(|i| {
            let x = i as f32 * 4.;
            (i, AABB::new(XYZ::new(x, 0., 0.), XYZ::new(x + 1., 1., 1.)))
        })
        .collect()
}
fn small() -> AABB {
    AABB::new(XYZ::new(0.25, 0.25, 0.25), XYZ::new(0.75, 0.75, 0.75))
}
#[test]
fn bounded_overlap_keeps_legacy_leaf_false_positives_and_independent_coverage_at_1_100_1000() {
    for n in [1, 100, 1000] {
        let items = entries(n);
        let tree = BvhIndex::build(items.clone());
        let adaptive = AdaptiveBoundsIndex::build(
            SpatialWorkloadProfile::static_bounds_ray(n, SpatialOptimizationPriority::QueryQuality),
            items.clone(),
            AdaptiveBoundsOptions::default(),
        )
        .unwrap();
        for q in [
            small(),
            AABB::new(XYZ::new(1., 1., 1.), XYZ::new(1., 1., 1.)),
            AABB::new(XYZ::new(-5., -5., -5.), XYZ::new(-4., -4., -4.)),
        ] {
            let oracle: Vec<_> = items
                .iter()
                .filter(|(_, b)| b.intersects(&q))
                .map(|(id, _)| id)
                .collect();
            let mut budget = SpatialQueryBudget::new(256, 32);
            let actual = tree.query_intersections_budgeted(&q, &mut budget).unwrap();
            assert_eq!(actual, tree.query_intersections(&q));
            assert!(oracle.iter().all(|id| actual.contains(id)));
            assert!(budget.nodes_used() > 0);
            let mut budget = SpatialQueryBudget::new(256, 32);
            let dispatched = adaptive.query_aabb_budgeted(&q, &mut budget).unwrap();
            assert_eq!(dispatched, adaptive.query_aabb(&q).unwrap());
            assert!(oracle.iter().all(|id| dispatched.contains(id)));
            if n == 1000 {
                assert!(budget.nodes_used() < 1000);
                assert!(budget.candidates_used() < 1000);
            }
        }
    }
}
#[test]
fn actual_budget_is_shared_and_failure_has_no_partial_result_or_index_mutation() {
    let items = entries(2);
    let tree = BvhIndex::build(items);
    let before = tree.query_intersections(&small());
    let mut budget = SpatialQueryBudget::new(2, 3);
    assert_eq!(
        tree.query_intersections_budgeted(&small(), &mut budget)
            .unwrap(),
        before
    );
    assert!(matches!(
        tree.query_intersections_budgeted(&small(), &mut budget),
        Err(SpatialQueryWorkError::Limit {
            kind: SpatialQueryWorkKind::Candidates,
            limit: 3,
            attempted: 4
        })
    ));
    assert_eq!(budget.nodes_used(), 2);
    assert_eq!(budget.candidates_used(), 2);
    assert_eq!(tree.query_intersections(&small()), before);
}
#[test]
fn invalid_bounds_and_zero_work_are_typed_including_empty_tree() {
    let tree = BVH::build(&[small()]);
    let empty = BVH::build(&[]);
    for q in [
        AABB::EMPTY,
        AABB::new(XYZ::new(f32::NAN, 0., 0.), XYZ::ZERO),
        AABB::new(XYZ::new(2., 0., 0.), XYZ::ZERO),
    ] {
        for tree in [&tree, &empty] {
            assert_eq!(
                tree.query_intersections_budgeted(&q, &mut SpatialQueryBudget::new(1, 1)),
                Err(SpatialQueryWorkError::InvalidBounds)
            );
        }
    }
    assert!(matches!(
        tree.query_intersections_budgeted(&small(), &mut SpatialQueryBudget::new(0, 1)),
        Err(SpatialQueryWorkError::Limit {
            kind: SpatialQueryWorkKind::Nodes,
            ..
        })
    ));
    assert!(matches!(
        tree.query_intersections_budgeted(&small(), &mut SpatialQueryBudget::new(1, 0)),
        Err(SpatialQueryWorkError::Limit {
            kind: SpatialQueryWorkKind::Candidates,
            ..
        })
    ));
    let mut zero = SpatialQueryBudget::new(0, 0);
    assert_eq!(
        empty
            .query_intersections_budgeted(&small(), &mut zero)
            .unwrap(),
        Vec::<usize>::new()
    );
    assert_eq!((zero.nodes_used(), zero.candidates_used()), (0, 0));
}
#[test]
fn median_sah_and_morton_use_the_same_bounded_kernel_without_geometry_reordering() {
    for strategy in [
        crate::BvhBuildStrategy::Median,
        crate::BvhBuildStrategy::SurfaceAreaHeuristic,
        crate::BvhBuildStrategy::LinearMorton,
    ] {
        let items = entries(100);
        let tree = BvhIndex::build_with_options(
            items.clone(),
            BvhBuildOptions {
                max_leaf_size: 1,
                strategy,
            },
        );
        let mut budget = SpatialQueryBudget::new(1000, 100);
        assert_eq!(
            tree.query_intersections_budgeted(&small(), &mut budget)
                .unwrap(),
            vec![&0]
        );
    }
}
#[test]
fn unsupported_backend_never_falls_back_to_unbounded_query() {
    let mut profile =
        SpatialWorkloadProfile::static_bounds_ray(2, SpatialOptimizationPriority::QueryQuality);
    profile.mutation = SpatialMutationPattern::SparseDynamic;
    let index =
        AdaptiveBoundsIndex::build(profile, entries(2), AdaptiveBoundsOptions::default()).unwrap();
    assert!(!index.query_aabb(&small()).unwrap().is_empty());
    let mut budget = SpatialQueryBudget::new(100, 100);
    assert!(matches!(
        index.query_aabb_budgeted(&small(), &mut budget),
        Err(AdaptiveBoundsError::UnsupportedBackend(_))
    ));
    assert_eq!((budget.nodes_used(), budget.candidates_used()), (0, 0));
}

#[test]
fn full_input_qualification_is_checked_once_and_invalid_refit_cannot_be_partial_hit() {
    let valid = small();
    let invalid = AABB::new(XYZ::new(f32::NAN, 0., 0.), XYZ::ZERO);
    let mut tree = BVH::build(&[valid, invalid]);
    assert_eq!(
        tree.query_intersections_budgeted(&valid, &mut SpatialQueryBudget::new(100, 100)),
        Err(SpatialQueryWorkError::InvalidBounds)
    );
    assert!(tree.refit(&[valid, valid]));
    assert!(
        tree.query_intersections_budgeted(&valid, &mut SpatialQueryBudget::new(100, 100))
            .is_ok()
    );
    assert!(tree.refit(&[valid, invalid]));
    assert_eq!(
        tree.query_intersections_budgeted(&valid, &mut SpatialQueryBudget::new(100, 100)),
        Err(SpatialQueryWorkError::InvalidBounds)
    );
    let mut overflow = SpatialQueryBudget::new(usize::MAX, usize::MAX);
    overflow.nodes = usize::MAX;
    assert_eq!(overflow.node(), Err(SpatialQueryWorkError::CounterOverflow));
}
