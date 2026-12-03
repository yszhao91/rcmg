//! 存续base引用保持唯一；真正分裂仍走原歧义合同，删除不按近似几何复活。
use super::*;
use alloc::collections::BTreeSet;

#[test]
fn first_extrude_retains_base_identity_and_new_top_does_not_make_original_ambiguous() {
    let mut allocate = allocator();
    let source = face(&[hole()], &mut allocate);
    let result = extrude_open_face(&source, &source.faces[0].id, 2.0, &mut allocate).unwrap();
    let old = super::super::index::elements(&source);
    let new = super::super::index::elements(&result.source)
        .into_iter()
        .collect::<BTreeSet<_>>();
    for vertex in &source.vertices {
        assert_eq!(
            result.source.vertices.iter().find(|v| v.id == vertex.id),
            Some(vertex)
        );
    }
    for edge in &source.edges {
        assert_eq!(
            result.source.edges.iter().find(|e| e.id == edge.id),
            Some(edge)
        );
    }
    for original in &old {
        assert!(new.contains(original), "base真实子形/组织身份必须存续");
        match original.kind {
            DirectBodyElementKind::Vertex
            | DirectBodyElementKind::Edge
            | DirectBodyElementKind::Loop => {
                assert_eq!(
                    result.evolution.resolve(original),
                    DirectBodyReferenceResolution::Unchanged
                );
            }
            DirectBodyElementKind::Face | DirectBodyElementKind::Shell => {
                assert_eq!(
                    result.evolution.resolve(original),
                    DirectBodyReferenceResolution::Replaced(original.clone())
                );
            }
            DirectBodyElementKind::Solid => panic!("原单面不能已有Solid"),
        }
    }
    assert!(result.evolution.deleted.is_empty());
    assert_ne!(result.primary_face, source.faces[0].id);
    assert!(result.evolution.generated.contains(&DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: result.primary_face.clone(),
    }));
    let mut covered = old
        .into_iter()
        .filter(|r| new.contains(r))
        .collect::<BTreeSet<_>>();
    covered.extend(
        result
            .evolution
            .modified
            .iter()
            .flat_map(|item| item.results.iter().cloned()),
    );
    covered.extend(result.evolution.generated.iter().cloned());
    assert_eq!(covered, new, "存续/修改/生成共同覆盖全源，不漏新top");
}

#[test]
fn new_top_vertices_have_known_translation_while_original_vertices_stay_unchanged() {
    let mut allocate = allocator();
    let source = face(&[hole()], &mut allocate);
    let result = extrude_open_face(&source, &source.faces[0].id, -2.0, &mut allocate).unwrap();
    assert_eq!(result.source.vertices.len(), 2 * source.vertices.len());
    for vertex in &source.vertices {
        let original = DirectBodyElementRef {
            kind: DirectBodyElementKind::Vertex,
            id: vertex.id.clone(),
        };
        assert_eq!(
            result.evolution.resolve(&original),
            DirectBodyReferenceResolution::Unchanged
        );
        assert_eq!(
            result.source.vertices.iter().find(|v| v.id == vertex.id),
            Some(vertex)
        );
        let expected = [
            vertex.position[0] - 2.0,
            vertex.position[1],
            vertex.position[2],
        ];
        let actual = result
            .evolution
            .generated
            .iter()
            .filter(|r| r.kind == DirectBodyElementKind::Vertex)
            .filter_map(|r| result.source.vertices.iter().find(|v| v.id == r.id))
            .filter(|v| v.position.map(f32::to_bits) == expected.map(f32::to_bits))
            .count();
        assert_eq!(
            actual, 1,
            "独立已知平移必须恰有一个新top Vertex，不坐标重命名"
        );
    }
}

#[test]
fn explicitly_deleted_source_never_resolves_by_similar_geometry_or_reused_index() {
    let original = DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: "old".into(),
    };
    let report = DirectBodyEvolution {
        deleted: vec![original.clone()],
        generated: vec![DirectBodyElementRef {
            kind: DirectBodyElementKind::Face,
            id: "new".into(),
        }],
        modified: vec![],
    };
    assert_eq!(
        report.resolve(&original),
        DirectBodyReferenceResolution::Deleted
    );
}
