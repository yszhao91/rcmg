//! 同壳两个分离分区依次外拉；公开作者入口、独立面积和未参与区域身份。
#![cfg(feature = "std")]
use rcmg_cad::api::analysis::measurement::{ExactFaceAreaOptions, measure_face_area};
use rcmg_cad::api::modeling::direct::*;

fn allocate(prefix: &str) -> impl FnMut() -> String + '_ {
    let mut serial = 0;
    move || {
        serial += 1;
        format!("{prefix}_{serial}")
    }
}

fn partitioned() -> (DirectBodySource, String, String) {
    let face = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0., 0., 0.],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [4., 0.], [4., 4.], [0., 4.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocate("face"),
    )
    .unwrap();
    let left = imprint_planar_face(
        &face,
        &face.faces[0].id,
        &[[0.5, 1.], [1.5, 1.], [1.5, 2.], [0.5, 2.]],
        &[],
        &mut allocate("left"),
    )
    .unwrap();
    let left_id = left.primary_face.clone();
    let background = left
        .source
        .faces
        .iter()
        .find(|face| face.id != left_id)
        .unwrap()
        .id
        .clone();
    let right = imprint_planar_face(
        &left.source,
        &background,
        &[[2.5, 1.], [3.5, 1.], [3.5, 2.], [2.5, 2.]],
        &[],
        &mut allocate("right"),
    )
    .unwrap();
    assert!(right.source.faces.iter().any(|face| face.id == left_id));
    assert_eq!(right.source.faces.len(), 3);
    assert_eq!(right.source.shells.len(), 1);
    assert_eq!(right.source.solids.len(), 0);
    area(&right.source, 16.);
    (right.source, left_id, right.primary_face)
}

fn area(source: &DirectBodySource, expected: f64) {
    let decoded = source.to_brep().unwrap();
    let actual = decoded
        .topology
        .faces
        .iter()
        .map(|face| {
            measure_face_area(&decoded.topology, face.id, ExactFaceAreaOptions::default()).unwrap()
        })
        .sum::<f64>();
    assert!((actual - expected).abs() < 1e-5, "area={actual}");
}

#[test]
fn separated_partitions_can_be_pulled_after_a_higher_sibling() {
    let (source, left_id, right_id) = partitioned();
    let left = pull_open_shell_face(&source, &left_id, 1., &mut allocate("raised_left")).unwrap();
    area(&left.source, 20.);
    let untouched = source
        .faces
        .iter()
        .find(|face| face.id == right_id)
        .unwrap();
    assert_eq!(
        left.source.faces.iter().find(|face| face.id == right_id),
        Some(untouched),
    );
    let old = left.source.clone();
    let decoded = old.to_brep().unwrap();
    let selected = decoded
        .topology
        .faces
        .iter()
        .find(|face| old.faces[face.id.0].id == right_id)
        .unwrap()
        .id;
    // 工具上下文不应因另一分区较高而先禁用；具体距离仍在提交时认证。
    decoded
        .certify_surface_face_pull(selected, old.tolerance)
        .unwrap();
    let right = pull_open_shell_face(&old, &right_id, 0.25, &mut allocate("raised_right")).unwrap();
    assert_eq!(old, left.source);
    assert_eq!(right.source.shells.len(), 1);
    assert!(!right.source.shells[0].closed);
    assert!(right.source.solids.is_empty());
    assert_eq!(right.source.faces.len(), 11);
    area(&right.source, 21.);
    let bytes = serde_json::to_vec(&right.source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reopened, right.source);
    reopened.to_brep().unwrap();
}

#[path = "direct_open_pull_finite_sweep/inward.rs"]
mod inward;
