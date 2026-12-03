//! R14真实成功step4 Source：负拉跨旧共享圈的单步公开入口回归。
#![cfg(feature = "std")]

use rcmg_cad::api::modeling::direct::{DirectBodySource, pull_solid_face};

fn closed(source: &DirectBodySource) {
    let decoded = source.to_brep().unwrap();
    let audit = rcmg_cad::audit_exact_solid(
        &decoded.topology,
        rcmg_cad::ExactSolidAuditOptions {
            tolerance: source.tolerance,
            ..rcmg_cad::ExactSolidAuditOptions::for_feature_result(&decoded.topology)
        },
    );
    assert!(audit.is_valid(), "原strict audit不放宽: {audit:?}");
    let diagnostics = audit.diagnostics.unwrap();
    assert!(diagnostics.solid_ready && diagnostics.parameterization_complete);
    assert!(diagnostics.boundary_edges.is_empty() && diagnostics.degenerate_edges.is_empty());
}

#[test]
fn actual_step4_negative_pull_across_shared_circle_preserves_closed_solid() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "fixtures/direct_circle_writer_eightmix_step4_height1_625.json"
    ))
    .unwrap();
    let cap = "negative-writer-4-375";
    assert_eq!(source.faces.len(), 22);
    assert_eq!(
        source
            .faces
            .iter()
            .find(|face| face.id == cap)
            .unwrap()
            .plane()
            .unwrap()
            .origin,
        [4., 0., 1.625]
    );
    let before = serde_json::to_vec(&source).unwrap();
    closed(&source);
    let mut allocations = 0;
    let next = pull_solid_face(&source, cap, -0.375, &mut || {
        allocations += 1;
        format!("actual-shared-ring-{allocations}")
    })
    .expect("真实同圈上下wall来源不能使Tool局部切向配对歧义");
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert_eq!(next.source.solids[0].id, source.solids[0].id);
    assert_eq!(next.source.shells[0].id, source.shells[0].id);
    assert_eq!(next.primary_faces.len(), 1);
    assert_eq!(
        next.source
            .faces
            .iter()
            .find(|face| face.id == next.primary_faces[0])
            .unwrap()
            .plane()
            .unwrap()
            .origin,
        [4., 0., 1.25]
    );
    assert_ne!(serde_json::to_vec(&next.source).unwrap(), before);
    closed(&next.source);
    let read: DirectBodySource =
        serde_json::from_str(&serde_json::to_string_pretty(&next.source).unwrap()).unwrap();
    assert_eq!(
        serde_json::to_vec(&read).unwrap(),
        serde_json::to_vec(&next.source).unwrap()
    );
    closed(&read);
}
