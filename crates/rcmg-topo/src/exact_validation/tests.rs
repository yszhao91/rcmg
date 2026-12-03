use super::*;
use crate::{BRepSolid, BRepTopology, FaceId, ShellId};

#[test]
fn empty_topology_has_no_error() {
    let report = validate_exact_brep(&BRepTopology::new(), ExactBRepValidationOptions::default());
    assert!(report.is_valid());
}

#[test]
fn shell_missing_face_is_reported() {
    let mut topology = BRepTopology::new();
    let shell_id = topology.add_shell(false);
    topology
        .get_shell_mut(shell_id)
        .unwrap()
        .add_face(FaceId(99));
    let report = validate_exact_brep(&topology, ExactBRepValidationOptions::default());
    assert!(report.issues.iter().any(|issue| matches!(
        issue.kind,
        ExactBRepValidationIssueKind::MissingShellFace(FaceId(99))
    )));
}

#[test]
fn solid_rejects_missing_shell() {
    let mut topology = BRepTopology::new();
    topology.solids.push(BRepSolid::new(ShellId(42)));
    let report = validate_exact_brep(&topology, ExactBRepValidationOptions::default());
    assert!(report.issues.iter().any(|issue| matches!(
        issue.kind,
        ExactBRepValidationIssueKind::MissingSolidShell(ShellId(42))
    )));
}

#[test]
fn closed_declaration_is_not_trusted() {
    let mut topology = BRepTopology::new();
    topology.add_shell(true);
    let report = validate_exact_brep(&topology, ExactBRepValidationOptions::default());
    assert!(!report.is_valid());
    assert!(report.shells.iter().any(|analysis| !analysis.closed));
}

#[test]
fn corrupt_shell_id_is_reported_without_indexing_by_it() {
    let mut topology = BRepTopology::new();
    topology.add_shell(false);
    topology.shells[0].id = ShellId(99);
    let report = validate_exact_brep(&topology, ExactBRepValidationOptions::default());
    assert!(report.issues.iter().any(|issue| matches!(
        issue.kind,
        ExactBRepValidationIssueKind::IdSlotMismatch {
            expected: 0,
            actual: 99
        }
    )));
}

#[test]
fn euler_characteristic_counts_annular_face_inner_loops() {
    // 两个环形台阶面各含一个内环；若把每张面错误地按 1 计数会得到 4。
    let euler = super::shell::euler_characteristic(6, 9, [0, 0, 0, 1, 1, 0, 0]);
    assert_eq!(euler, 2);
}
