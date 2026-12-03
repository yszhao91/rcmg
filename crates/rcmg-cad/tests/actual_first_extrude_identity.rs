//! 真实OS C01的首次挤出：base原身份/原数据持续存在，新cap是新身份。
#![cfg(feature = "std")]
use rcmg_cad::api::modeling::direct::{
    DirectBodyElementKind as Kind, DirectBodyElementRef, DirectBodyFaceSurface,
    DirectBodyReferenceResolution, DirectBodySource, extrude_open_face,
};

fn fixture() -> DirectBodySource {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "fixtures/direct_first_extrude_actual_c01.json"
    ))
    .unwrap();
    source.to_brep().unwrap();
    assert_eq!(source.version, 4);
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (4, 4, 1)
    );
    assert!(
        source
            .vertices
            .iter()
            .all(|v| v.tolerance.to_bits() == 1.0e-5f32.to_bits())
    );
    source
}

fn reference(kind: Kind, id: &str) -> DirectBodyElementRef {
    DirectBodyElementRef {
        kind,
        id: id.into(),
    }
}

fn first_extrude(distance: f32) {
    let source = fixture();
    let original = source.clone();
    let mut serial = 0;
    let change = extrude_open_face(&source, &source.faces[0].id, distance, &mut || {
        serial += 1;
        format!("first_extrude_identity_{serial}")
    })
    .unwrap();
    assert_eq!(source, original, "原输入不可改写");
    assert!(serial > 0);
    let next = &change.source;
    let decoded = next.to_brep().unwrap();
    assert_eq!(next.version, 4);
    assert_eq!(
        (next.vertices.len(), next.edges.len(), next.faces.len()),
        (8, 12, 6)
    );
    for old in &source.vertices {
        assert_eq!(
            next.vertices.iter().find(|v| v.id == old.id),
            Some(old),
            "base Vertex必须逐行保点/容差/ID，不以新同坐标Vertex替代"
        );
        assert_eq!(
            change.evolution.resolve(&reference(Kind::Vertex, &old.id)),
            DirectBodyReferenceResolution::Unchanged
        );
    }
    for old in &source.edges {
        assert_eq!(
            next.edges.iter().find(|e| e.id == old.id),
            Some(old),
            "base Edge必须逐行保端点/原支撑/裁剪/退化标志/ID"
        );
        assert_eq!(
            change.evolution.resolve(&reference(Kind::Edge, &old.id)),
            DirectBodyReferenceResolution::Unchanged
        );
    }
    for old in &source.loops {
        let retained = next.loops.iter().find(|ring| ring.id == old.id).unwrap();
        assert_eq!(retained, old, "真实C01原base环无需重建身份或改绕向");
    }
    let old_face = &source.faces[0];
    let base = next.faces.iter().find(|f| f.id == old_face.id).unwrap();
    assert_eq!(base.surface, old_face.surface);
    assert_eq!(base.outer_loop, old_face.outer_loop);
    assert_eq!(base.inner_loops, old_face.inner_loops);
    assert_ne!(change.primary_face, old_face.id, "新cap必须新身份");
    let cap = next
        .faces
        .iter()
        .find(|f| f.id == change.primary_face)
        .unwrap();
    let DirectBodyFaceSurface::Plane(cap_plane) = &cap.surface else {
        panic!("真实cap必须Plane")
    };
    assert_eq!(cap_plane.origin[2].to_bits(), distance.to_bits());
    let base_id = decoded.index[&base.id].index;
    let cap_id = decoded.index[&cap.id].index;
    let normal_sign = |at: usize| {
        let face = &decoded.topology.faces[at];
        if face.orientation == rcmg_topo::FaceOrientation::Reversed {
            -1.0
        } else {
            1.0
        }
    };
    assert!(
        normal_sign(base_id) * distance < 0.0,
        "base向外，不能为保原行破坏闭壳法向"
    );
    assert!(normal_sign(cap_id) * distance > 0.0, "cap朝拉伸方向");
    let shell = next
        .shells
        .iter()
        .find(|s| s.id == source.shells[0].id)
        .unwrap();
    assert!(shell.closed);
    assert_eq!(shell.faces.len(), 6);
    assert_eq!(next.solids.len(), 1);
    assert_eq!(next.solids[0].outer_shell, shell.id);
    for prior in source.plane_supports.iter().flatten() {
        assert!(next.plane_supports.iter().flatten().any(|row| row == prior));
    }
    for prior in source.planar_vertex_parameters.iter().flatten() {
        assert!(
            next.planar_vertex_parameters
                .iter()
                .flatten()
                .any(|row| row == prior)
        );
    }
    for prior in source.planar_edge_parameters.iter().flatten() {
        assert!(
            next.planar_edge_parameters
                .iter()
                .flatten()
                .any(|row| row == prior)
        );
    }
    assert!(
        change.evolution.deleted.is_empty(),
        "原base子形及组织身份未丢失"
    );
    assert!(
        change
            .evolution
            .generated
            .contains(&reference(Kind::Face, &cap.id))
    );
    for old in &source.vertices {
        assert!(
            !change
                .evolution
                .modified
                .iter()
                .any(|m| m.source == reference(Kind::Vertex, &old.id)),
            "保留原V不能再以一对多演化使旧引用歧义"
        );
    }
    for old in &source.edges {
        assert!(
            !change
                .evolution
                .modified
                .iter()
                .any(|m| m.source == reference(Kind::Edge, &old.id))
        );
    }
    let bytes = serde_json::to_vec(next).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&reopened, next);
    reopened.to_brep().unwrap();
}

#[test]
fn actual_os_c01_first_extrude_preserves_base_identity_both_signed_directions() {
    for distance in [0.174_114_7, -0.174_114_7] {
        first_extrude(distance);
    }
}

#[test]
fn actual_os_c01_distance_rejection_is_atomic_before_persistent_id_allocation() {
    let source = fixture();
    for distance in [0., f32::NAN, f32::INFINITY, 1.0e-6] {
        let saved = source.clone();
        let mut calls = 0;
        let result = extrude_open_face(&source, &source.faces[0].id, distance, &mut || {
            calls += 1;
            format!("rejected_{calls}")
        });
        assert!(result.is_err());
        assert_eq!(calls, 0);
        assert_eq!(source, saved);
    }
}
