//! 原始盒独立穷举、保守误报与状态更新合同；不复制BVH遍历。
use rcmg_core::XYZ;
use rcmg_geometry::{AABB, AabbInputError};
use rcmg_spatial::query_work::{SpatialQueryBudget, SpatialQueryWorkError, SpatialQueryWorkKind};
use rcmg_spatial::{BVH, BvhBuildOptions, BvhBuildStrategy, BvhIndex, BvhIndexError};
fn box_at(x: f32, z: f32) -> AABB {
    AABB::try_from_min_max(XYZ::new(x, 0., z), XYZ::new(x + 1., 1., z + 1.)).unwrap()
}
fn oracle(bounds: &[AABB], query: &AABB) -> Vec<usize> {
    bounds
        .iter()
        .enumerate()
        .filter_map(|(id, b)| {
            [
                (b.min.x, b.max.x, query.min.x, query.max.x),
                (b.min.y, b.max.y, query.min.y, query.max.y),
                (b.min.z, b.max.z, query.min.z, query.max.z),
            ]
            .iter()
            .all(|(lo, hi, qlo, qhi)| lo <= qhi && hi >= qlo)
            .then_some(id)
        })
        .collect()
}
#[test]
fn all_build_strategies_match_brute_force_and_refit_preserves_ordinals() {
    let source: Vec<_> = (0..97)
        .map(|i| box_at((i % 11) as f32 * 3., (i / 11) as f32 * 4.))
        .collect();
    for strategy in [
        BvhBuildStrategy::Median,
        BvhBuildStrategy::SurfaceAreaHeuristic,
        BvhBuildStrategy::LinearMorton,
    ] {
        let mut tree = BVH::try_build_with_options(
            &source,
            BvhBuildOptions {
                max_leaf_size: 8,
                strategy,
            },
            source.len(),
        )
        .unwrap();
        let nodes = tree.node_count();
        for step in -2..40 {
            let query = box_at(step as f32, 3.);
            let exact = tree.query_aabb_intersections(&query).unwrap();
            assert_eq!(exact, oracle(&source, &query));
            assert!(
                exact
                    .iter()
                    .all(|id| tree.query_intersections(&query).contains(id))
            );
        }
        let moved: Vec<_> = source
            .iter()
            .map(|b| AABB::try_from_min_max(b.min + XYZ::Y * 12., b.max + XYZ::Y * 12.).unwrap())
            .collect();
        tree.refit_checked(&moved).unwrap();
        assert_eq!(tree.node_count(), nodes);
        for b in &moved {
            assert_eq!(tree.query_aabb_intersections(b).unwrap(), oracle(&moved, b));
        }
        assert!(tree.capacity_bytes() <= BVH::median_build_capacity_bound(source.len()).unwrap());
    }
}
#[test]
fn leaf_false_positives_are_preserved_but_exact_queries_filter_and_charge_them() {
    let bounds = [box_at(0., 0.), box_at(9., 0.)];
    let query = box_at(4., 0.);
    let tree = BVH::try_build_with_options(
        &bounds,
        BvhBuildOptions {
            max_leaf_size: 8,
            ..Default::default()
        },
        2,
    )
    .unwrap();
    assert_eq!(tree.query_intersections(&query), [0, 1]);
    assert!(tree.query_aabb_intersections(&query).unwrap().is_empty());
    let mut budget = SpatialQueryBudget::new(1, 2);
    assert!(
        tree.query_aabb_intersections_budgeted(&query, &mut budget)
            .unwrap()
            .is_empty()
    );
    assert_eq!((budget.nodes_used(), budget.candidates_used()), (1, 2));
    let mut small = SpatialQueryBudget::new(1, 1);
    assert!(matches!(
        tree.query_aabb_intersections_budgeted(&query, &mut small),
        Err(SpatialQueryWorkError::Limit {
            kind: SpatialQueryWorkKind::Candidates,
            ..
        })
    ));
    let typed = BvhIndex::build([(91, bounds[0]), (17, bounds[1])]);
    assert_eq!(typed.query_aabb_intersections(&bounds[1]).unwrap(), [&17]);
}
#[test]
fn checked_aabb_and_updates_reject_invalid_input_before_changing_tree() {
    assert_eq!(
        AABB::try_from_min_max(XYZ::ZERO, XYZ::splat(f32::NAN)),
        Err(AabbInputError::NonFinite)
    );
    assert_eq!(
        AABB::try_from_min_max(XYZ::ONE, XYZ::ZERO),
        Err(AabbInputError::Inverted)
    );
    assert!(AABB::EMPTY.validate().is_err());
    let bounds = [box_at(0., 0.), box_at(9., 0.)];
    assert!(matches!(
        BVH::try_build_with_options(&bounds, Default::default(), 1),
        Err(BvhIndexError::PrimitiveBudget { .. })
    ));
    let mut tree = BVH::try_build_with_options(&bounds, Default::default(), 2).unwrap();
    let before = format!("{:?}", tree.nodes());
    let mut invalid = bounds;
    invalid[1].max.x = f32::INFINITY;
    assert!(matches!(
        tree.refit_checked(&invalid),
        Err(BvhIndexError::InvalidBounds { index: 1, .. })
    ));
    assert!(matches!(
        tree.refit_checked(&[]),
        Err(BvhIndexError::BoundsCountMismatch { .. })
    ));
    assert_eq!(format!("{:?}", tree.nodes()), before);
    assert_eq!(tree.query_aabb_intersections(&bounds[1]).unwrap(), [1]);
    assert_eq!(
        tree.query_aabb_intersections(&AABB::EMPTY),
        Err(SpatialQueryWorkError::InvalidBounds)
    );
    let empty = BVH::build(&[]);
    assert_eq!(
        empty.query_aabb_intersections(&AABB::EMPTY),
        Err(SpatialQueryWorkError::InvalidBounds)
    );
}
#[test]
fn ray_admission_and_degenerate_touch_keep_existing_numeric_contracts() {
    let plane = AABB::try_from_min_max(XYZ::ZERO, XYZ::new(1., 1., 0.)).unwrap();
    let tree = BVH::try_build_with_options(&[plane], Default::default(), 1).unwrap();
    assert_eq!(
        tree.traverse_ray_checked(XYZ::new(0., 0., 1.), XYZ::new(0., 0., -1e-12))
            .unwrap(),
        [0]
    );
    assert_eq!(
        tree.traverse_ray_checked(XYZ::ZERO, XYZ::ZERO),
        Err(BvhIndexError::InvalidRay)
    );
    assert_eq!(
        tree.traverse_ray_checked(XYZ::splat(f32::NAN), XYZ::Z),
        Err(BvhIndexError::InvalidRay)
    );
    let touch = AABB::try_from_min_max(XYZ::ONE - XYZ::Z, XYZ::ONE - XYZ::Z).unwrap();
    assert_eq!(tree.query_aabb_intersections(&touch).unwrap(), [0]);
    let huge = AABB::try_from_min_max(XYZ::splat(-f32::MAX), XYZ::splat(f32::MAX)).unwrap();
    let huge_tree = BVH::try_build_with_options(&[huge], Default::default(), 1).unwrap();
    assert_eq!(huge_tree.query_aabb_intersections(&plane).unwrap(), [0]);
    // 保留原Xor在多层树、零厚度盒和极小方向上的真实回归场景。
    let planes: Vec<_> = (0..128)
        .map(|i| {
            AABB::try_from_min_max(
                XYZ::new(i as f32 * 2., 0., 0.),
                XYZ::new(i as f32 * 2. + 1., 1., 0.),
            )
            .unwrap()
        })
        .collect();
    let many = BVH::try_build_with_options(
        &planes,
        BvhBuildOptions {
            max_leaf_size: 4,
            strategy: BvhBuildStrategy::Median,
        },
        128,
    )
    .unwrap();
    let hits = many
        .traverse_ray_checked(XYZ::new(40., 0., 1.), XYZ::new(0., 0., -1e-12))
        .unwrap();
    assert!(hits.contains(&20) && hits.len() <= 4);
    assert!(
        many.traverse_ray_checked(XYZ::new(40., -1., 1.), XYZ::new(0., 0., -1.))
            .unwrap()
            .is_empty()
    );
}
