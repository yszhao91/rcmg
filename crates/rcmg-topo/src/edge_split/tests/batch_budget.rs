use super::batch_fixture::*;
use crate::edge_split::batch::{add, allocation};
use crate::*;
use rcmg_core::XYZ;

#[test]
fn every_explicit_structure_budget_is_enforced_before_original_writes() {
    for field in 0..6 {
        let mut t = two_faces();
        let before = witness(&t);
        let mut b = budget();
        match field {
            0 => b.max_input_elements = 0,
            1 => b.max_edges = 0,
            2 => b.max_points = 0,
            3 => b.max_new_vertices = 0,
            4 => b.max_loop_occurrences = 9,
            _ => b.max_pcurves = 9,
        }
        let cuts = [point(0.75, 0), point(0.25, 1)];
        assert_eq!(
            split_brep_edges(
                &mut t,
                &[EdgeSplitRequest {
                    edge: EdgeId(0),
                    points: &cuts
                }],
                &[XYZ::new(1.5, 0.0, 0.0), XYZ::new(0.5, 0.0, 0.0)],
                1e-5,
                b
            ),
            Err(EdgeSplitBatchError::BudgetExceeded)
        );
        assert_eq!(witness(&t), before);
    }
}

#[test]
fn exact_output_budgets_allow_shared_reverse_occurrences() {
    let mut t = two_faces();
    let cuts = [point(0.75, 0), point(0.25, 1)];
    let mut b = budget();
    b.max_loop_occurrences = 12;
    b.max_pcurves = 12;
    split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &cuts,
        }],
        &[XYZ::new(1.5, 0.0, 0.0), XYZ::new(0.5, 0.0, 0.0)],
        1e-5,
        b,
    )
    .unwrap();
    assert_eq!(t.pcurves.len(), 12);
}

#[test]
fn all_controlled_reservation_failures_leave_safe_original_storage_untouched() {
    let mut observed = 0;
    let mut succeeded = false;
    for fail_at in 0..96 {
        let mut t = two_faces();
        let before = witness(&t);
        let cuts = [point(0.75, 0), point(0.25, 1)];
        let result = {
            let _reset = allocation::fail_after(fail_at);
            split_brep_edges(
                &mut t,
                &[EdgeSplitRequest {
                    edge: EdgeId(0),
                    points: &cuts,
                }],
                &[XYZ::new(1.5, 0.0, 0.0), XYZ::new(0.5, 0.0, 0.0)],
                1e-5,
                budget(),
            )
        };
        match result {
            Err(EdgeSplitBatchError::AllocationFailed) => {
                observed += 1;
                assert_eq!(witness(&t), before);
            }
            Ok(_) => {
                succeeded = true;
                break;
            }
            other => panic!("非预期故障: {other:?}"),
        }
    }
    assert!(
        succeeded && observed > 8,
        "必须覆盖预检/装配/候选预留多个故障点"
    );
}

#[test]
fn checked_count_and_real_capacity_overflow_are_errors() {
    assert_eq!(
        add(usize::MAX, 1),
        Err(EdgeSplitBatchError::CapacityOverflow)
    );
    let mut values = alloc::vec![42_u8];
    assert_eq!(
        allocation::reserve(&mut values, usize::MAX),
        Err(EdgeSplitBatchError::AllocationFailed)
    );
    assert_eq!(values, alloc::vec![42]);
}
