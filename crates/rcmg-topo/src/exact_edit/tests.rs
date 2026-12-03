use super::*;
use crate::{BRepSolid, BRepTopology, ExactBRepValidationOptions, ShellId};

#[test]
fn invalid_transaction_does_not_replace_target() {
    let mut topology = BRepTopology::new();
    let mut transaction =
        ExactBRepTransaction::begin(&mut topology, ExactBRepValidationOptions::default());
    transaction
        .topology_mut()
        .solids
        .push(BRepSolid::new(ShellId(99)));
    assert!(matches!(
        transaction.commit(),
        Err(ExactBRepCommitError::InvalidTopology(_))
    ));
    assert!(topology.solids.is_empty());
}

#[test]
fn unexpected_command_identity_rolls_back_batch() {
    let mut topology = BRepTopology::new();
    let result = apply_exact_brep_commands(
        &mut topology,
        [ExactBRepCommand::AddShell {
            expected: ShellId(7),
            closed: false,
            faces: alloc::vec::Vec::new(),
        }],
        ExactBRepValidationOptions::default(),
    );
    assert!(matches!(
        result,
        Err(ExactBRepCommandBatchError::Command { .. })
    ));
    assert!(topology.shells.is_empty());
}
