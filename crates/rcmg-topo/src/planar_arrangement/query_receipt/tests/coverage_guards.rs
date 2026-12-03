//! 完整性/工作额度失败不产生冷态可发布回执；不以局部K冒完整旧目录。
use super::coverage::{from_entries, index, source};
use super::*;
use rcmg_core::XYZ;
use rcmg_spatial::{AABB, query_work::SpatialQueryBudget};

#[test]
fn missing_or_nonconservative_line_bbox_rejects_before_sealing_coverage() {
    let inputs = vec![
        input(4, [[-1., 0.], [1., 0.]]),
        input(97, [[0., -1.], [0., 1.]]),
    ];
    let all = BTreeSet::from([4, 97]);
    let valid = index(&inputs);
    for spatial in [
        index(&inputs[..1]),
        from_entries(
            valid
                .entries()
                .map(|(id, bounds)| {
                    (
                        *id,
                        if *id == 97 {
                            AABB::new(XYZ::new(5., 5., 0.), XYZ::new(6., 6., 0.))
                        } else {
                            *bounds
                        },
                    )
                })
                .collect(),
        ),
    ] {
        let mut receipt =
            PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), 1).unwrap();
        assert_eq!(
            receipt.cover_pairs(
                &spatial,
                &all,
                source,
                &mut SpatialQueryBudget::new(1000, 1000)
            ),
            Err(Error::InvalidInput)
        );
        assert!(receipt.coverage.is_none());
        assert!(receipt.arrangement().is_none());
        assert!(matches!(receipt.into_cache(), Err(Error::InvalidStage)));
    }
}

#[test]
fn separate_subset_covers_cannot_claim_cross_pairs_or_export_cold_graph() {
    let inputs = vec![
        input(4, [[-1., 0.], [1., 0.]]),
        input(97, [[0., -1.], [0., 1.]]),
    ];
    let spatial = index(&inputs);
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), 1).unwrap();
    assert_eq!(
        receipt.select_sources_for_qualification(&BTreeSet::from([4]), 6),
        Err(Error::InvalidStage)
    );
    let mut work = SpatialQueryBudget::new(1000, 1000);
    receipt
        .cover_pairs(&spatial, &BTreeSet::from([4]), source, &mut work)
        .unwrap();
    receipt
        .cover_pairs(&spatial, &BTreeSet::from([97]), source, &mut work)
        .unwrap();
    assert_eq!(
        receipt.select_sources_for_qualification(&BTreeSet::from([4, 97]), 6),
        Err(Error::InvalidStage)
    );
    assert!(receipt.memo.is_empty());
    receipt
        .cover_pairs(&spatial, &BTreeSet::from([4, 97]), source, &mut work)
        .unwrap();
    assert_eq!(receipt.memo.len(), 1);
    receipt
        .select_sources_for_qualification(&BTreeSet::from([4, 97]), 6)
        .unwrap();
    assert!(matches!(receipt.into_cache(), Err(Error::InvalidStage)));
}

#[test]
fn spatial_and_pair_and_cold_port_limits_fail_without_a_truncated_success() {
    let inputs = vec![
        input(4, [[-1., 0.], [1., 0.]]),
        input(97, [[0., -1.], [0., 1.]]),
    ];
    let sources = BTreeSet::from([4, 97]);
    let spatial = index(&inputs);
    for (query_limit, nodes, candidates) in [(1, 0, 1000), (1, 1000, 0), (0, 1000, 1000)] {
        let mut receipt =
            PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), query_limit).unwrap();
        assert_eq!(
            receipt.cover_pairs(
                &spatial,
                &sources,
                source,
                &mut SpatialQueryBudget::new(nodes, candidates)
            ),
            Err(Error::Budget)
        );
        assert!(receipt.arrangement().is_none());
        assert!(matches!(receipt.into_cache(), Err(Error::InvalidStage)));
    }
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), 1).unwrap();
    receipt
        .cover_pairs(
            &spatial,
            &sources,
            source,
            &mut SpatialQueryBudget::new(1000, 1000),
        )
        .unwrap();
    assert_eq!(
        receipt.select_sources_for_qualification(&sources, 5),
        Err(Error::Budget)
    );
    assert!(matches!(receipt.into_cache(), Err(Error::InvalidStage)));
}

#[test]
fn successful_cold_source_allowance_does_not_raise_final_edit_policy() {
    let inputs = vec![
        input(4, [[-1., 0.], [1., 0.]]),
        input(97, [[0., -1.], [0., 1.]]),
    ];
    let sources = BTreeSet::from([4, 97]);
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(5), 1).unwrap();
    receipt
        .cover_pairs(
            &index(&inputs),
            &sources,
            source,
            &mut SpatialQueryBudget::new(1000, 1000),
        )
        .unwrap();
    receipt
        .select_sources_for_qualification(&sources, 6)
        .unwrap();
    no_errors(receipt.arrangement().unwrap());
    assert_eq!(receipt.select_sources(&sources), Err(Error::Budget));
    assert!(matches!(receipt.into_cache(), Err(Error::InvalidStage)));
}
