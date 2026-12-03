//! 原三笔Source公开推拉回归；不以中性Sewing子门替代完整作者事务。
use crate::api::modeling::direct::{DirectBodySource, pull_open_shell_face};
use alloc::format;

#[test]
fn actual_source33_and_nominal_micro_pulls_keep_old_identity_roots_and_complete_native_source() {
    let cases = [
        (
            include_str!("../../../tests/fixtures/direct_root_line_actual33_open_pull_before.json"),
            "body_14f1d675-d64f-4633-b5e0-ecb10e571832",
        ),
        (
            include_str!("../../../tests/fixtures/direct_open_pull_actual_micro_false_before.json"),
            "r7_cross_probe_nominal_y_zero_false_39",
        ),
        (
            include_str!("../../../tests/fixtures/direct_open_pull_actual_micro_true_before.json"),
            "r7_cross_probe_nominal_y_zero_true_39",
        ),
    ];
    for (fixture, target) in cases {
        let source: DirectBodySource = serde_json::from_str(fixture).unwrap();
        let before = serde_json::to_vec(&source).unwrap();
        source.to_brep().unwrap();
        let face = source.faces.iter().find(|f| f.id == target).unwrap();
        let loop_id = &face.outer_loop;
        let count = source
            .loops
            .iter()
            .find(|l| &l.id == loop_id)
            .unwrap()
            .edges
            .len();
        let mut allocated = 0;
        let result = pull_open_shell_face(&source, target, 0.25, &mut || {
            allocated += 1;
            format!("actual-seam-{target}-{allocated}")
        })
        .unwrap();
        let next = &result.source;
        assert!(allocated > 0);
        assert_eq!(next.version, source.version);
        assert_eq!(next.tolerance.to_bits(), source.tolerance.to_bits());
        assert_eq!(
            (next.vertices.len(), next.edges.len(), next.faces.len()),
            (
                source.vertices.len() + count,
                source.edges.len() + 2 * count,
                source.faces.len() + count
            )
        );
        for old in &source.vertices {
            let new = next.vertices.iter().find(|new| new.id == old.id).unwrap();
            assert_eq!(
                serde_json::to_vec(old).unwrap(),
                serde_json::to_vec(new).unwrap()
            );
        }
        for old in &source.edges {
            let new = next.edges.iter().find(|new| new.id == old.id).unwrap();
            assert_eq!(
                serde_json::to_vec(old).unwrap(),
                serde_json::to_vec(new).unwrap()
            );
        }
        for old in source.faces.iter().filter(|f| f.id != target) {
            let new = next.faces.iter().find(|new| new.id == old.id).unwrap();
            assert_eq!(
                serde_json::to_vec(old).unwrap(),
                serde_json::to_vec(new).unwrap()
            );
        }
        assert_eq!(
            serde_json::to_vec(&next.roots).unwrap(),
            serde_json::to_vec(&source.roots).unwrap()
        );
        assert!(next.faces.iter().any(|f| f.id == result.primary_face));
        assert!(!next.faces.iter().any(|f| f.id == target));
        let decoded = next.to_brep().unwrap();
        decoded.topology.validate().unwrap();
        let encoded = serde_json::to_vec(next).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(serde_json::to_vec(&reopened).unwrap(), encoded);
        reopened.to_brep().unwrap();
        assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    }
}
