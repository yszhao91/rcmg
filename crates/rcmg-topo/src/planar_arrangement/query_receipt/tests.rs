//! 查询scope与激活scope分离；原Line测试适配器不得回近似求交。
use super::*;
use super::{PlanarPairRelation as Relation, PlanarQueryError as Error};
use crate::planar_arrangement::{
    PlanarArrangementCache, PlanarCurveChange,
    connections::adapter::{Line, Policy, input, no_errors},
};
use alloc::{collections::BTreeSet, vec, vec::Vec};
mod coverage;
mod coverage_guards;
mod guards;
mod slots;

fn fresh(
    inputs: Vec<PlanarCurveInput<usize, Line>>,
    ports: usize,
) -> PlanarArrangementCache<usize, Line, Policy> {
    PlanarArrangementCache::build_with_connections(inputs, Default::default(), Policy(ports))
}

#[test]
fn point_and_disjoint_memo_move_through_baseline_activation_and_reselection() {
    let inputs = vec![
        input(0, [[-1., 0.], [1., 0.]]),
        input(10, [[3., 0.], [4., 0.]]),
        input(100, [[0., -1.], [0., 1.]]),
    ];
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(10), 3).unwrap();
    assert_eq!(receipt.query_pair(&0, &100), Ok(Relation::Point));
    assert_eq!(receipt.query_pair(&100, &0), Ok(Relation::Point));
    assert_eq!(receipt.query_pair(&10, &100), Ok(Relation::Disjoint));
    assert_eq!(receipt.query_pair(&100, &10), Ok(Relation::Disjoint));
    assert_eq!(receipt.memo.len(), 2);
    receipt.select_sources(&BTreeSet::from([0])).unwrap();
    assert_eq!(receipt.arrangement().unwrap().half_edges.len(), 2);
    receipt.activate_source(&100).unwrap();
    assert_eq!(receipt.memo.len(), 2);
    let expected = fresh(vec![inputs[0].clone(), inputs[2].clone()], 10);
    assert_eq!(receipt.arrangement().unwrap(), expected.arrangement());
    receipt.select_sources(&BTreeSet::from([0, 10])).unwrap();
    receipt.activate_source(&100).unwrap();
    assert_eq!(receipt.memo.len(), 3);
    let expected = fresh(inputs.clone(), 10);
    assert_eq!(receipt.arrangement().unwrap(), expected.arrangement());
    let cache = receipt.into_cache().unwrap();
    no_errors(cache.arrangement());
    assert_eq!(cache.arrangement(), expected.arrangement());
}

#[test]
fn overlap_two_slots_preserve_exact_parameters_while_moving_one_owner() {
    let inputs = vec![
        input(10, [[0., 0.], [2., 0.]]),
        input(1, [[1., 0.], [3., 0.]]),
    ];
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(8), 1).unwrap();
    assert_eq!(receipt.query_pair(&10, &1), Ok(Relation::Overlap));
    assert_eq!(receipt.query_pair(&1, &10), Ok(Relation::Overlap));
    let evidence = receipt.spare.overlap_evidence[&(1, 10)].clone();
    receipt.select_sources(&BTreeSet::from([10])).unwrap();
    receipt.activate_source(&1).unwrap();
    assert!(receipt.spare.overlap_evidence.is_empty());
    assert_eq!(
        receipt.cache.as_ref().unwrap().records.pair_hits[&(1, 10)].len(),
        2
    );
    receipt.select_sources(&BTreeSet::from([10])).unwrap();
    assert_eq!(receipt.spare.overlap_evidence.len(), 1);
    receipt.activate_source(&1).unwrap();
    assert_eq!(receipt.memo.len(), 1);
    let cache = receipt.into_cache().unwrap();
    for (old, new) in evidence
        .iter()
        .zip(&cache.records.overlap_evidence[&(1, 10)])
    {
        assert_eq!(old.point_bounds, new.point_bounds);
        for side in 0..2 {
            assert!(old.parameters[side].compare(&new.parameters[side]).is_eq());
        }
    }
    assert_eq!(cache.arrangement(), fresh(inputs, 8).arrangement());
    assert!(
        cache
            .arrangement()
            .half_edges
            .iter()
            .enumerate()
            .any(|(at, h)| at < h.twin && cache.arrangement().atom_sources(at).unwrap().len() == 2)
    );
}

#[test]
fn thousand_catalog_candidates_do_not_consume_local_source_ports() {
    let mut inputs = vec![input(0, [[0., -1.], [0., 1.]])];
    for id in 1..1000 {
        let x = 10. + id as f32 * 2.;
        inputs.push(input(id, [[x, -1.], [x, 1.]]));
    }
    inputs.push(input(1000, [[-1., 0.], [1., 0.]]));
    let mut receipt =
        PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), 1000).unwrap();
    for id in 0..1000 {
        assert_eq!(
            receipt.query_pair(&1000, &id),
            Ok(if id == 0 {
                Relation::Point
            } else {
                Relation::Disjoint
            })
        );
    }
    assert_eq!(receipt.memo.len(), 1000);
    assert_eq!(receipt.spare.pair_hits.len(), 1);
    receipt.select_sources(&BTreeSet::from([0])).unwrap();
    receipt.activate_source(&1000).unwrap();
    assert_eq!(receipt.memo.len(), 1000);
    let graph = receipt.arrangement().unwrap();
    no_errors(graph);
    assert_eq!((graph.nodes.len(), graph.half_edges.len()), (5, 8));
    assert!(
        graph
            .half_edges
            .iter()
            .all(|h| h.source_id == 0 || h.source_id == 1000)
    );
    assert_eq!(
        graph,
        fresh(vec![inputs[0].clone(), inputs[1000].clone()], 6).arrangement()
    );
}

#[test]
fn consumed_original_cache_keeps_normal_upsert_remove_invalidation() {
    let inputs = vec![
        input(0, [[-1., 0.], [1., 0.]]),
        input(1, [[0., -1.], [0., 1.]]),
    ];
    let mut receipt = PlanarQueryReceipt::new(&inputs, Default::default(), Policy(6), 1).unwrap();
    receipt.query_pair(&0, &1).unwrap();
    receipt.select_sources(&BTreeSet::from([0])).unwrap();
    receipt.activate_source(&1).unwrap();
    let mut cache = receipt.into_cache().unwrap();
    let moved = input(1, [[3., -1.], [3., 1.]]);
    let report = cache.update([PlanarCurveChange::Upsert(moved.clone())]);
    assert_eq!(report.recomputed_pair_queries, 1);
    assert!(cache.records.pair_hits.is_empty() && cache.records.line_evidence.is_empty());
    assert_eq!(
        cache.arrangement(),
        fresh(vec![inputs[0].clone(), moved], 6).arrangement()
    );
    cache.update([PlanarCurveChange::Remove(1)]);
    assert_eq!(
        cache.arrangement(),
        fresh(vec![inputs[0].clone()], 6).arrangement()
    );
}
