//! 原dense apply只作顺序控制；稀疏投影逐出现/slot/side/位型一致，不复制求交。
use super::*;
use crate::planar_arrangement::intersections::{
    EventRef, SplitOccurrence, apply, apply_certified, collect_with_connections,
};

type Occurrence = (usize, usize, usize, usize, [u32; 5]);
fn occurrences(input: &[Vec<SplitOccurrence<'_, usize>>]) -> Vec<Vec<Occurrence>> {
    input
        .iter()
        .map(|row| {
            row.iter()
                .map(|entry| {
                    let SplitOccurrence::Intersection { event, side } = entry else {
                        panic!()
                    };
                    let EventRef::Pair { sources, slot, hit } = event else {
                        panic!()
                    };
                    (
                        sources.0,
                        sources.1,
                        *slot,
                        *side,
                        [
                            hit.point[0].to_bits(),
                            hit.point[1].to_bits(),
                            hit.first_parameter.to_bits(),
                            hit.second_parameter.to_bits(),
                            u32::from(hit.tangent),
                        ],
                    )
                })
                .collect()
        })
        .collect()
}

#[test]
fn sparse_failed_pair_projection_keeps_original_canonical_diagnostic_order() {
    let inputs = vec![
        input(97, [[3., 0.], [4., 0.]]),
        input(4, [[0., 0.], [1., 0.]]),
        input(21, [[0., 3.], [1., 3.]]),
    ];
    let mut records = collect_with_connections(&inputs, 1.0e-5, &Policy(6));
    // 只验证错误投影顺序；这些手工坏记录不作为有效求交证书消费。
    records.uncertified.extend([(4, 4), (21, 97)]);
    let mut dense = (0..3).map(|_| Vec::new()).collect::<Vec<_>>();
    let mut sparse = (0..3).map(|_| Vec::new()).collect::<Vec<_>>();
    let mut original = Vec::new();
    let mut actual = Vec::new();
    apply(&inputs, &records, &mut dense, &mut original);
    apply_certified(&inputs, &records, &mut sparse, &mut actual);
    assert_eq!(actual, original);
    assert_eq!(
        actual
            .iter()
            .map(|entry| &entry.source_ids)
            .collect::<Vec<_>>(),
        vec![&vec![4, 4], &vec![21, 97]]
    );
    assert_eq!(occurrences(&sparse), occurrences(&dense));
}

#[test]
fn sparse_apply_preserves_arbitrary_original_input_order_and_both_overlap_slots() {
    let original = [
        input(97, [[0., 0.], [2., 0.]]),
        input(4, [[0.5, 0.], [3., 0.]]),
        input(21, [[1., -1.], [1., 1.]]),
        input(900, [[8., 0.], [9., 0.]]),
    ];
    for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1], [1, 3, 0, 2]] {
        let inputs = order.map(|slot| original[slot].clone());
        let records = collect_with_connections(&inputs, 1.0e-5, &Policy(16));
        let mut dense = (0..4).map(|_| Vec::new()).collect::<Vec<_>>();
        let mut sparse = (0..4).map(|_| Vec::new()).collect::<Vec<_>>();
        let mut dense_diagnostics = Vec::new();
        let mut sparse_diagnostics = Vec::new();
        apply(&inputs, &records, &mut dense, &mut dense_diagnostics);
        apply_certified(&inputs, &records, &mut sparse, &mut sparse_diagnostics);
        assert_eq!(occurrences(&sparse), occurrences(&dense));
        assert_eq!(sparse_diagnostics, dense_diagnostics);
        assert_eq!(records.pair_hits[&(4, 97)].len(), 2);
        let overlap = occurrences(&sparse)
            .into_iter()
            .flatten()
            .filter(|(a, b, _, _, _)| (*a, *b) == (4, 97))
            .collect::<Vec<_>>();
        assert_eq!(overlap.len(), 4);
        assert_eq!(
            overlap
                .iter()
                .filter(|(_, _, slot, _, _)| *slot == 0)
                .count(),
            2
        );
        assert_eq!(
            overlap
                .iter()
                .filter(|(_, _, slot, _, _)| *slot == 1)
                .count(),
            2
        );
    }
}
