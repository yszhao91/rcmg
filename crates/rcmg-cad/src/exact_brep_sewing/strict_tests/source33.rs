//! 原真实Source33：正面积窄面与不同stored Vertex不能在只读复制中被世界tol吞掉。
use super::*;
use crate::api::modeling::direct::DirectBodySource;

#[test]
fn actual_source33_copy_preserves_participating_identity_and_positive_thin_face() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../tests/fixtures/direct_root_line_actual33_open_pull_before.json"
    ))
    .unwrap();
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (33, 46, 14)
    );
    let before = serde_json::to_vec(&source).unwrap();
    let decoded = source.to_brep().unwrap();
    let topology = &decoded.topology;
    let inputs = [ExactBRepSewingInput {
        source_name: "original",
        topology,
        faces: topology.faces.iter().map(|f| f.id).collect(),
    }];
    let result = sew_brep_faces_with_boundary::<CertifiedF32Boundary>(
        &inputs,
        options(),
        &BRepSewingSeams::default(),
    )
    .unwrap();
    let maps = &result.input_maps[0];
    assert_eq!(
        (maps.vertices.len(), maps.edges.len(), maps.faces.len()),
        (31, 43, 14)
    );
    assert_eq!(
        maps.vertices
            .values()
            .collect::<alloc::collections::BTreeSet<_>>()
            .len(),
        31
    );
    assert_eq!(
        maps.edges
            .values()
            .map(|m| m.target)
            .collect::<alloc::collections::BTreeSet<_>>()
            .len(),
        43
    );
    for (old, new) in &maps.vertices {
        let a = topology.vertices[old.0].point;
        let b = result.topology.vertices[new.0].point;
        assert_eq!(
            [a.x, a.y, a.z].map(f32::to_bits),
            [b.x, b.y, b.z].map(f32::to_bits)
        );
    }
    let face = FaceId(decoded.index["body_b82d76c2-560e-4b82-8e8a-3a30601bbbd2"].index);
    let target = maps.faces.iter().find(|(old, _)| *old == face).unwrap().1;
    let ring = &result.topology.loops[result.topology.faces[target.0].outer_loop.0];
    assert_eq!(ring.edges.len(), 4);
    assert_eq!(
        ring.edges
            .iter()
            .map(|u| u.edge_id)
            .collect::<alloc::collections::BTreeSet<_>>()
            .len(),
        4
    );
    for usage in &ring.edges {
        let edge = &result.topology.edges[usage.edge_id.0];
        assert!(!edge.degenerate);
        assert_ne!(edge.start_vertex, edge.end_vertex);
    }
    result.topology.validate().unwrap();
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
}
