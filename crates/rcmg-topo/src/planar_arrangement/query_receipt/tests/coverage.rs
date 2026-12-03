//! 空间宽相只封完整覆盖；同Cache先全旧资格，再全候选，再局部发布。
use super::*;
use rcmg_core::XYZ;
use rcmg_spatial::{
    AABB, AdaptiveBoundsIndex, AdaptiveBoundsOptions, SpatialOptimizationPriority,
    SpatialWorkloadProfile, query_work::SpatialQueryBudget,
};

// 显式late-bound借用投影；泛型Some构造器没有该高阶生命周期签名。
pub(super) fn source(id: &usize) -> Option<&usize> {
    Some(id)
}

pub(super) fn index(inputs: &[PlanarCurveInput<usize, Line>]) -> AdaptiveBoundsIndex<usize> {
    from_entries(
        inputs
            .iter()
            .map(|input| {
                let points = input.curve.points.map(|p| XYZ::new(p[0], p[1], 0.));
                (input.source_id, AABB::from_points(&points))
            })
            .collect(),
    )
}

pub(super) fn from_entries(entries: Vec<(usize, AABB)>) -> AdaptiveBoundsIndex<usize> {
    AdaptiveBoundsIndex::build(
        SpatialWorkloadProfile::static_bounds_ray(
            entries.len(),
            SpatialOptimizationPriority::QueryQuality,
        ),
        entries,
        AdaptiveBoundsOptions::default(),
    )
    .unwrap()
}

#[test]
fn complete_old_and_pending_cover_reuse_same_cache_before_returning_to_local_ports() {
    let mut inputs = vec![
        input(70, [[0., 0.], [2., 0.]]),
        input(9, [[1., 0.], [3., 0.]]),
        input(3, [[0., -1.], [0., 1.]]),
    ];
    for id in 100..132 {
        let x = id as f32;
        inputs.push(input(id, [[x, -1.], [x, 1.]]));
    }
    inputs.reverse(); // 目录slot与source顺序不同，最终Cache仍保原稳定ID。
    let old = inputs
        .iter()
        .map(|input| input.source_id)
        .collect::<BTreeSet<_>>();
    let old_inputs = inputs.clone();
    inputs.push(input(999, [[1.5, -1.], [1.5, 1.]]));
    let all = inputs
        .iter()
        .map(|input| input.source_id)
        .collect::<BTreeSet<_>>();
    let spatial = index(&inputs);
    let mut work = SpatialQueryBudget::new(100_000, 10_000);
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(16), 20).unwrap();
    receipt
        .cover_pairs(&spatial, &old, source, &mut work)
        .unwrap();
    receipt.select_sources_for_qualification(&old, 256).unwrap();
    let expected = fresh(old_inputs, 256);
    no_errors(receipt.arrangement().unwrap());
    assert_eq!(receipt.arrangement().unwrap(), expected.arrangement());
    assert_eq!(receipt.memo.len(), 2); // 两真实pair，远处Miss未N²枚举。
    assert_eq!(receipt.source_components().count(), 33);
    let cache_address = receipt.cache.as_ref().unwrap() as *const _;
    receipt
        .cover_pairs(&spatial, &all, source, &mut work)
        .unwrap();
    receipt.select_sources_for_qualification(&all, 256).unwrap();
    assert_eq!(receipt.cache.as_ref().unwrap() as *const _, cache_address);
    assert_eq!(receipt.memo.len(), 4);
    assert_eq!(
        receipt.arrangement().unwrap(),
        fresh(inputs.clone(), 256).arrangement()
    );
    receipt.select_sources(&BTreeSet::from([9, 70])).unwrap();
    receipt.activate_source(&999).unwrap();
    assert_eq!(receipt.memo.len(), 4);
    let local = inputs
        .iter()
        .filter(|input| [9, 70, 999].contains(&input.source_id))
        .cloned()
        .collect();
    assert_eq!(
        receipt.arrangement().unwrap(),
        fresh(local, 16).arrangement()
    );
    no_errors(receipt.arrangement().unwrap());
    assert!(receipt.into_cache().is_ok());
}

#[test]
fn spatial_false_positive_is_memoized_miss_and_missing_pair_only_uses_sealed_cover() {
    let inputs = vec![
        input(97, [[0., 0.], [2., 2.]]),
        input(4, [[0., 2.], [0.5, 2.]]),
        input(21, [[1., 0.], [1., 3.]]),
    ];
    let sources = BTreeSet::from([4, 21, 97]);
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(8), 3).unwrap();
    let mut work = SpatialQueryBudget::new(1000, 1000);
    receipt
        .cover_pairs(&index(&inputs), &sources, source, &mut work)
        .unwrap();
    assert_eq!(receipt.memo.len(), 2);
    assert_eq!(receipt.memo[&(4, 97)], Ok(Relation::Disjoint));
    assert_eq!(receipt.memo[&(21, 97)], Ok(Relation::Point));
    let used = (work.nodes_used(), work.candidates_used());
    assert!(used.0 > 0 && used.1 >= 3);
    assert_eq!(receipt.query_pair(&4, &21), Ok(Relation::Disjoint));
    assert_eq!(receipt.memo.len(), 2);
    receipt
        .select_sources_for_qualification(&sources, 8)
        .unwrap();
    assert_eq!(receipt.memo.len(), 2);
    assert_eq!((work.nodes_used(), work.candidates_used()), used);
    assert_eq!(
        receipt.arrangement().unwrap(),
        fresh(inputs.clone(), 8).arrangement()
    );
    assert!(matches!(receipt.into_cache(), Err(Error::InvalidStage)));
}

#[test]
fn mixed_catalog_projection_runs_once_per_entry_and_does_not_treat_face_as_line() {
    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
    enum Entry {
        Edge(usize),
        Face(usize),
    }
    let inputs = vec![
        input(70, [[-1., 0.], [1., 0.]]),
        input(9, [[0., -1.], [0., 1.]]),
    ];
    let source_bounds = index(&inputs);
    let mut entries = source_bounds
        .entries()
        .map(|(id, bounds)| (Entry::Edge(*id), *bounds))
        .collect::<Vec<_>>();
    entries.push((
        Entry::Face(70),
        AABB::new(XYZ::new(-2., -2., 0.), XYZ::new(2., 2., 0.)),
    ));
    let spatial = AdaptiveBoundsIndex::build(
        SpatialWorkloadProfile::static_bounds_ray(3, SpatialOptimizationPriority::QueryQuality),
        entries,
        AdaptiveBoundsOptions::default(),
    )
    .unwrap();
    let calls = core::cell::Cell::new(0);
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), 1).unwrap();
    receipt
        .cover_pairs(
            &spatial,
            &BTreeSet::from([9, 70]),
            |entry| {
                calls.set(calls.get() + 1);
                match entry {
                    Entry::Edge(id) => Some(id),
                    Entry::Face(_) => None,
                }
            },
            &mut SpatialQueryBudget::new(1000, 1000),
        )
        .unwrap();
    assert_eq!(calls.get(), 3);
    receipt.select_sources(&BTreeSet::from([9, 70])).unwrap();
    assert_eq!(receipt.memo.len(), 1);
    assert_eq!(
        receipt.arrangement().unwrap(),
        fresh(inputs.clone(), 6).arrangement()
    );
}

#[test]
fn complete_cold_scope_keeps_far_key_conflict_and_same_original_component() {
    let mut inputs = vec![
        input(4, [[0., 0.], [1., 0.]]),
        input(97, [[10., 0.], [11., 0.]]),
    ];
    inputs[0].curve.keys[1] = Some(77);
    inputs[1].curve.keys[0] = Some(77);
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(4), 0).unwrap();
    let sources = BTreeSet::from([4, 97]);
    receipt
        .cover_pairs(
            &index(&inputs),
            &sources,
            source,
            &mut SpatialQueryBudget::new(1000, 1000),
        )
        .unwrap();
    receipt
        .select_sources_for_qualification(&sources, 4)
        .unwrap();
    assert!(receipt.memo.is_empty());
    assert_eq!(
        receipt.source_components().cloned().collect::<Vec<_>>(),
        vec![sources]
    );
    assert_eq!(
        receipt.arrangement().unwrap(),
        fresh(inputs.clone(), 4).arrangement()
    );
    assert!(
        receipt
            .arrangement()
            .unwrap()
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity
                == crate::planar_arrangement::PlanarDiagnosticSeverity::Error)
    );
    assert!(matches!(receipt.into_cache(), Err(Error::InvalidStage)));
}
