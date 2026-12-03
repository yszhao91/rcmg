//! 原生圆边界与一般裁剪共同消费原FacePair/Boolean，不以折线样本充当On证书。
#![cfg(feature = "std")]

use rcmg_cad::api::modeling::direct::{
    DirectBodyPlane, DirectBodySource, PlanarCircleRequest, create_planar_circle,
    extrude_open_face, pull_solid_face,
};
use rcmg_cad::exact_face_pair_intersection::{
    ExactFacePairIntersectionOptions, intersect_analytic_face_pair,
};
use rcmg_topo::{FaceId, SurfaceGeometry};

fn cylinder(origin: [f32; 3], radius: f32, height: f32, prefix: &str) -> DirectBodySource {
    let mut count = 0;
    let mut allocator = || {
        count += 1;
        format!("{prefix}-{count}")
    };
    let circle = create_planar_circle(
        PlanarCircleRequest {
            plane: DirectBodyPlane {
                origin,
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            center: [0., 0.],
            radius,
            tolerance: 1e-5,
        },
        &mut allocator,
    )
    .unwrap();
    extrude_open_face(&circle, &circle.faces[0].id, height, &mut allocator)
        .unwrap()
        .source
}

fn top(source: &DirectBodySource) -> FaceId {
    FaceId(
        source
            .faces
            .iter()
            .position(|face| face.plane().is_some() && !face.reversed)
            .unwrap(),
    )
}

#[path = "exact_native_boundary_on_trim/full_circle.rs"]
mod full_circle;

#[test]
fn noncoincident_circle_supports_still_use_original_inside_outside_clipping() {
    let source = cylinder([4., 0., 0.], 1., 1., "original");
    let a = source.to_brep().unwrap();
    for (radius, expected) in [(0.5, 1), (2., 0)] {
        let tool = cylinder([4., 0., 1.], radius, 0.5, "different-support");
        let b = tool.to_brep().unwrap();
        let side = b
            .topology
            .faces
            .iter()
            .find(|face| matches!(face.surface, SurfaceGeometry::CurveExtrusion { .. }))
            .unwrap()
            .id;
        let hit = intersect_analytic_face_pair(
            &a.topology,
            top(&source),
            &b.topology,
            side,
            ExactFacePairIntersectionOptions {
                geometric_tolerance: source.tolerance,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            hit.curves.len(),
            expected,
            "不同圆支撑不得因近域策略被当作On"
        );
    }
}

#[test]
fn translated_nonunit_circle_public_pull_rebuilds_real_watertight_solid() {
    for (origin, radius) in [
        ([0., 0., 0.], 2.),
        ([4., 0., 0.], 1.),
        ([-8., 16., 0.], 0.5),
        ([32., -16., 8.], 4.),
    ] {
        let source = cylinder(origin, radius, 1., "original");
        let before = serde_json::to_vec(&source).unwrap();
        let cap = source.faces[top(&source).0].id.clone();
        let mut count = 0;
        let next = pull_solid_face(&source, &cap, 0.5, &mut || {
            count += 1;
            format!("next-{count}")
        })
        .unwrap();
        assert_eq!(serde_json::to_vec(&source).unwrap(), before);
        assert_eq!(next.source.solids[0].id, source.solids[0].id);
        assert_eq!(next.source.shells[0].id, source.shells[0].id);
        let decoded = next.source.to_brep().unwrap();
        let audit = rcmg_cad::audit_exact_solid(
            &decoded.topology,
            rcmg_cad::ExactSolidAuditOptions {
                tolerance: source.tolerance,
                ..Default::default()
            },
        );
        assert!(audit.is_valid(), "{origin:?}/{radius}: {audit:?}");
        let diagnostics = audit.diagnostics.unwrap();
        assert!(diagnostics.boundary_edges.is_empty());
        assert!(diagnostics.degenerate_edges.is_empty());
        assert!(diagnostics.solid_ready);
    }
}

fn actual_step3_source() -> DirectBodySource {
    serde_json::from_str(include_str!(
        "fixtures/direct_circle_writer_eightmix_step3_height1_5.json"
    ))
    .unwrap()
}

#[test]
fn actual_step3_nonunit_extrusion_parameter_keeps_each_native_boundary_whole() {
    let source = actual_step3_source();
    let decoded = source.to_brep().unwrap();
    let cap = FaceId(
        source
            .faces
            .iter()
            .position(|f| f.id == "negative-writer-3-279")
            .unwrap(),
    );
    let mut checked = 0;
    for face in &decoded.topology.faces {
        let SurfaceGeometry::CurveExtrusion { profile, direction } = &face.surface else {
            continue;
        };
        let rcmg_topo::CurveGeometry::CircularArc { center, .. } = profile else {
            continue;
        };
        if center.z != 1.375 || direction.z != 0.375 {
            continue;
        }
        for reverse in [false, true] {
            let result = if reverse {
                intersect_analytic_face_pair(
                    &decoded.topology,
                    cap,
                    &decoded.topology,
                    face.id,
                    ExactFacePairIntersectionOptions {
                        geometric_tolerance: source.tolerance,
                        ..Default::default()
                    },
                )
            } else {
                intersect_analytic_face_pair(
                    &decoded.topology,
                    face.id,
                    &decoded.topology,
                    cap,
                    ExactFacePairIntersectionOptions {
                        geometric_tolerance: source.tolerance,
                        ..Default::default()
                    },
                )
            }
            .unwrap();
            assert_eq!(
                result.curves.len(),
                1,
                "原实际wall不得被反投影抖动拆成多段: {:?}/{reverse}/{result:?}",
                face.id
            );
            let interval = result.curves[0].interval;
            assert!(
                ((interval.end - interval.start).abs() - core::f32::consts::FRAC_PI_2).abs()
                    <= source.tolerance
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 8, "真实4张wall与两个operand顺序必须全部覆盖");
}

#[test]
fn actual_step3_source_repeats_next_positive_pull_without_degenerate_open_partition() {
    let source = actual_step3_source();
    let before = serde_json::to_vec(&source).unwrap();
    let mut allocated = 0;
    let next = pull_solid_face(&source, "negative-writer-3-279", 0.125, &mut || {
        allocated += 1;
        format!("actual-step3-next-{allocated}")
    })
    .unwrap();
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert_eq!(next.source.solids[0].id, source.solids[0].id);
    assert_eq!(next.source.shells[0].id, source.shells[0].id);
    assert_eq!(next.primary_faces.len(), 1);
    let cap = next
        .source
        .faces
        .iter()
        .find(|f| f.id == next.primary_faces[0])
        .unwrap();
    assert_eq!(cap.plane().unwrap().origin, [4., 0., 1.625]);
    let decoded = next.source.to_brep().unwrap();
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
