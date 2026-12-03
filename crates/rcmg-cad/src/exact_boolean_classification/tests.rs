use super::{
    BooleanFragmentDecision, BooleanOperandSide, OtherSolidNeighborhood,
    classify_boolean_fragment, classify_boolean_result_neighborhoods,
};
use crate::ExactBooleanOperation;

#[test]
fn tool_union_boundary_is_not_discarded_without_coincidence_evidence() {
    let decision = classify_boolean_fragment(
        ExactBooleanOperation::Union,
        BooleanOperandSide::Tool,
        OtherSolidNeighborhood {
            negative_inside: true,
            positive_inside: false,
        },
    );

    assert_eq!(decision, BooleanFragmentDecision::Keep);
}

#[test]
fn membership_truth_table_preserves_boundary_orientation() {
    let cases = [
        (
            ExactBooleanOperation::Union,
            BooleanOperandSide::Target,
            false,
            false,
            BooleanFragmentDecision::Keep,
        ),
        (
            ExactBooleanOperation::Union,
            BooleanOperandSide::Target,
            true,
            true,
            BooleanFragmentDecision::Discard,
        ),
        (
            ExactBooleanOperation::Intersection,
            BooleanOperandSide::Tool,
            true,
            false,
            BooleanFragmentDecision::Keep,
        ),
        (
            ExactBooleanOperation::Difference,
            BooleanOperandSide::Tool,
            true,
            true,
            BooleanFragmentDecision::KeepReversed,
        ),
        (
            ExactBooleanOperation::SymmetricDifference,
            BooleanOperandSide::Target,
            true,
            false,
            BooleanFragmentDecision::Discard,
        ),
    ];

    for (operation, owner, negative_inside, positive_inside, expected) in cases {
        assert_eq!(
            classify_boolean_fragment(
                operation,
                owner,
                OtherSolidNeighborhood {
                    negative_inside,
                    positive_inside,
                },
            ),
            expected,
        );
    }
}

#[test]
fn full_result_membership_discards_an_internal_target_face() {
    let decision = classify_boolean_result_neighborhoods(
        ExactBooleanOperation::Union,
        OtherSolidNeighborhood {
            negative_inside: true,
            positive_inside: true,
        },
        OtherSolidNeighborhood {
            negative_inside: false,
            positive_inside: false,
        },
    );

    assert_eq!(decision, BooleanFragmentDecision::Discard);
}

#[test]
fn full_result_membership_reverses_a_difference_cavity_face() {
    let decision = classify_boolean_result_neighborhoods(
        ExactBooleanOperation::Difference,
        OtherSolidNeighborhood {
            negative_inside: true,
            positive_inside: true,
        },
        OtherSolidNeighborhood {
            negative_inside: true,
            positive_inside: false,
        },
    );

    assert_eq!(decision, BooleanFragmentDecision::KeepReversed);
}
