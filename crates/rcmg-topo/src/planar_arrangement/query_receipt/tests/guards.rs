//! 图端口/查询工作/输入绑定分别守门；active证书不是全旧网业务证明。
use super::*;
use crate::planar_arrangement::{PlanarDiagnosticSeverity, ToleranceConnections};

#[test]
fn actual_point_overlap_ports_and_independent_query_work_remain_bounded() {
    for (second, relation, lower, exact) in [
        ([[0., -1.], [0., 1.]], Relation::Point, 5, 6),
        ([[0., 0.], [2., 0.]], Relation::Overlap, 7, 8),
    ] {
        let inputs = vec![input(0, [[-1., 0.], [1., 0.]]), input(1, second)];
        for ports in [lower, exact] {
            let mut receipt =
                PlanarQueryReceipt::new(&inputs, Default::default(), Policy(ports), 1).unwrap();
            assert_eq!(receipt.query_pair(&0, &1), Ok(relation));
            receipt.select_sources(&BTreeSet::from([0])).unwrap();
            let result = receipt.activate_source(&1);
            if ports == lower {
                assert_eq!(result, Err(Error::Budget));
                assert!(receipt.arrangement().is_none());
                assert_eq!(receipt.into_cache().err(), Some(Error::InvalidStage));
            } else {
                result.unwrap();
                no_errors(receipt.arrangement().unwrap());
            }
        }
    }
    let inputs = vec![
        input(0, [[0., 0.], [1., 0.]]),
        input(1, [[2., 0.], [3., 0.]]),
    ];
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(4), 0).unwrap();
    assert_eq!(
        receipt.select_sources(&BTreeSet::from([0, 1])),
        Err(Error::Budget)
    );
    assert_eq!(receipt.into_cache().err(), Some(Error::InvalidStage));
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(2), 0).unwrap();
    receipt.select_sources(&BTreeSet::new()).unwrap();
    receipt.activate_source(&1).unwrap();
    no_errors(receipt.arrangement().unwrap());
}

#[test]
fn duplicate_unknown_policy_and_invalid_stage_cannot_escape_as_cache() {
    let inputs = vec![
        input(0, [[0., 0.], [1., 0.]]),
        input(1, [[2., 0.], [3., 0.]]),
    ];
    let duplicate = vec![inputs[0].clone(), inputs[0].clone()];
    assert_eq!(
        PlanarQueryReceipt::new(&duplicate, Default::default(), Policy(4), 1).err(),
        Some(Error::InvalidInput)
    );
    assert_eq!(
        PlanarQueryReceipt::new(&inputs, Default::default(), ToleranceConnections, 1).err(),
        Some(Error::InvalidInput)
    );
    assert_eq!(
        PlanarQueryReceipt::new(&inputs, Default::default(), Policy(4), usize::MAX).err(),
        Some(Error::CapacityOverflow)
    );
    assert_eq!(
        PlanarQueryReceipt::new(&inputs, Default::default(), Policy(4), 1)
            .unwrap()
            .into_cache()
            .err(),
        Some(Error::InvalidStage)
    );
    for pair in [(0, 0), (0, 99)] {
        let mut receipt =
            PlanarQueryReceipt::new(&inputs, Default::default(), Policy(4), 1).unwrap();
        assert_eq!(
            receipt.query_pair(&pair.0, &pair.1),
            Err(Error::InvalidInput)
        );
        assert_eq!(receipt.into_cache().err(), Some(Error::InvalidStage));
    }
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(4), 1).unwrap();
    assert_eq!(
        receipt.select_sources(&BTreeSet::from([99])),
        Err(Error::InvalidInput)
    );
    assert_eq!(receipt.into_cache().err(), Some(Error::InvalidStage));
}

#[test]
fn original_graph_diagnostic_keeps_real_source_ids_not_generic_empty_error() {
    let mut inputs = vec![
        input(21, [[0., 0.], [1., 0.]]),
        input(97, [[1., 0.], [1., 1.]]),
    ];
    inputs[0].curve.keys = [Some(0), Some(1)];
    inputs[1].curve.keys = [Some(9), Some(10)];
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), 1).unwrap();
    assert_eq!(receipt.query_pair(&21, &97), Ok(Relation::Point));
    receipt.select_sources(&BTreeSet::from([21, 97])).unwrap();
    let graph = receipt.arrangement().unwrap();
    assert!(
        graph
            .diagnostics
            .iter()
            .any(|d| d.severity == PlanarDiagnosticSeverity::Error
                && d.source_ids.contains(&21)
                && d.source_ids.contains(&97))
    );
    let fresh = fresh(inputs.clone(), 6);
    assert_eq!(graph, fresh.arrangement());
}
