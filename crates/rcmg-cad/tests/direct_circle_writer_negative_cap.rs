//! 原第四次Pull失败Writer的同字节Source DTO回归；只消费原公共Pull/serde/audit。
#![cfg(feature = "std")]
use rcmg_cad::api::modeling::direct::{DirectBodySource, pull_solid_face};

fn original() -> DirectBodySource {
    serde_json::from_str(include_str!(
        "fixtures/direct_circle_writer_negative_cap_height1_25.json"
    ))
    .expect("真实Negative Writer源DTO必须按原codec读取")
}

fn closed(source: &DirectBodySource) {
    let decoded = source.to_brep().expect("混合serde重读后原作者准入必须保持");
    let audit = rcmg_cad::audit_exact_solid(
        &decoded.topology,
        rcmg_cad::ExactSolidAuditOptions {
            tolerance: source.tolerance,
            ..rcmg_cad::ExactSolidAuditOptions::for_feature_result(&decoded.topology)
        },
    );
    assert!(audit.is_valid(), "原strict audit不能因重建放宽: {audit:?}");
    let diagnostics = audit.diagnostics.unwrap();
    assert!(diagnostics.solid_ready);
    assert!(diagnostics.boundary_edges.is_empty() && diagnostics.degenerate_edges.is_empty());
    assert!(diagnostics.parameterization_complete);
}

fn sequence(distances: &[f32]) {
    let mut source = original();
    assert_eq!(source.version, 3);
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (12, 20, 10)
    );
    assert!(
        source
            .edges
            .iter()
            .any(|edge| edge.parameter_range[1].to_bits() == 0x40490fda)
    );
    let mut cap = "body_6f777afc-8808-4880-844a-6ab7cde949ee".to_owned();
    assert_eq!(
        source
            .faces
            .iter()
            .find(|face| face.id == cap)
            .unwrap()
            .plane()
            .unwrap()
            .origin,
        [4., 0., 1.25]
    );
    let solid = source.solids[0].id.clone();
    let shell = source.shells[0].id.clone();
    closed(&source);
    let mut height = 1.25_f32;
    let mut allocations = 0_usize;
    for (step, &distance) in distances.iter().enumerate() {
        let before = serde_json::to_vec(&source).unwrap();
        let result = pull_solid_face(&source, &cap, distance, &mut || {
            allocations += 1;
            format!("negative-writer-{step}-{allocations}")
        });
        eprintln!(
            "XOR_NEGATIVE_WRITER_PULL step={step} distance={distance} result={:?}; allocations={allocations}",
            result.as_ref().map(|next| next.source.faces.len())
        );
        assert_eq!(serde_json::to_vec(&source).unwrap(), before);
        let next = result.unwrap_or_else(|error| panic!("真实源后继step={step}失败: {error:?}"));
        assert_eq!(next.source.solids.len(), 1);
        assert_eq!(next.source.shells.len(), 1);
        assert_eq!(next.source.solids[0].id, solid);
        assert_eq!(next.source.shells[0].id, shell);
        assert_eq!(next.primary_faces.len(), 1);
        cap = next.primary_faces[0].clone();
        height += distance;
        assert!(height > 0.);
        assert_eq!(
            next.source
                .faces
                .iter()
                .find(|face| face.id == cap)
                .unwrap()
                .plane()
                .unwrap()
                .origin,
            [4., 0., height]
        );
        assert_ne!(serde_json::to_vec(&next.source).unwrap(), before);
        closed(&next.source);
        source = if step % 2 == 0 {
            let saved = serde_json::to_string_pretty(&next.source).unwrap();
            let read: DirectBodySource = serde_json::from_str(&saved).unwrap();
            assert_eq!(
                serde_json::to_vec(&read).unwrap(),
                serde_json::to_vec(&next.source).unwrap()
            );
            read
        } else {
            next.source
        };
        closed(&source);
    }
}

#[test]
fn actual_negative_writer_cap_fourth_pull_keeps_original_closed_solid() {
    sequence(&[0.25]);
}

#[test]
fn actual_negative_writer_cap_eight_mixed_pulls_survive_source_serde_roundtrips() {
    sequence(&[0.25, -0.125, 0.375, -0.25, 0.125, -0.375, 0.5, -0.25]);
}

#[test]
fn actual_negative_writer_cap_pulls_across_original_middle_ring_without_cracks() {
    sequence(&[0.25, -0.75, 1., -0.5, 0.25]);
}
