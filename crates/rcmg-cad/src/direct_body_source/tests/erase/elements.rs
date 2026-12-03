//! 六种元素的真实删除，旧Edge heal与其余作者/native/ID保真。
use super::*;
use DirectBodyElementKind as Kind;
use alloc::collections::BTreeSet;
mod roots;
fn target(kind: Kind, id: &str) -> DirectBodyElementRef {
    DirectBodyElementRef {
        kind,
        id: id.into(),
    }
}
fn apply(before: &DirectBodySource, selected: &[DirectBodyElementRef]) -> DirectBodyEraseChange {
    let mut n = 0;
    let result = erase_body_elements(before, selected, Default::default(), &mut || {
        n += 1;
        format!("delete-new-{n}")
    })
    .unwrap();
    result.source.to_brep().unwrap();
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(&result.source).unwrap();
        let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(read, result.source);
        read.to_brep().unwrap();
    }
    result
}
#[test]
fn face_delete_preserves_boundary_and_native_instead_of_erasing_its_edges() {
    let mut allocate = allocator();
    let (base, face) = unit(&mut allocate);
    let before = draw(&base, &face, RING[0], RING[1], &mut allocate).source;
    assert!(
        before
            .plane_supports
            .as_ref()
            .is_some_and(|rows| !rows.is_empty())
    );
    let original = before.clone();
    let result = erase_body_elements(
        &before,
        &[target(Kind::Face, &face)],
        Default::default(),
        &mut || panic!("删单面不需新ID"),
    )
    .unwrap();
    assert_eq!(result.source.faces.len(), before.faces.len() - 1);
    assert!(!result.source.faces.iter().any(|f| f.id == face));
    assert_eq!(result.source.edges, before.edges);
    assert_eq!(result.source.vertices, before.vertices);
    assert_eq!(
        result.source.planar_edge_parameters,
        before.planar_edge_parameters
    );
    assert_eq!(
        result.source.planar_vertex_parameters,
        before.planar_vertex_parameters
    );
    assert_eq!(result.source.plane_supports, before.plane_supports);
    assert!(result.source.solids.is_empty());
    assert!(result.source.shells.iter().all(|s| !s.closed));
    for f in &result.source.faces {
        assert!(before.faces.contains(f));
    }
    assert!(
        result
            .evolution
            .deleted
            .contains(&target(Kind::Face, &face))
    );
    assert!(result.removed_edges.is_empty());
    assert!(result.primary_faces.is_empty());
    result.source.to_brep().unwrap();
    assert_eq!(before, original);
}
#[test]
fn vertex_delete_retires_incident_edges_and_dependent_faces_atomically() {
    let (before, _) = unit(&mut allocator());
    let vertex = &before.vertices[0].id;
    let incident = before
        .edges
        .iter()
        .filter(|e| e.start_vertex == *vertex || e.end_vertex == *vertex)
        .map(|e| e.id.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(incident.len(), 3);
    let dependent = before
        .faces
        .iter()
        .filter(|f| {
            core::iter::once(&f.outer_loop)
                .chain(&f.inner_loops)
                .any(|l| {
                    before
                        .loops
                        .iter()
                        .find(|q| &q.id == l)
                        .unwrap()
                        .edges
                        .iter()
                        .any(|e| incident.contains(&e.edge_id))
                })
        })
        .map(|f| f.id.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(dependent.len(), 3);
    let result = apply(&before, &[target(Kind::Vertex, vertex)]);
    assert_eq!(
        (
            result.source.vertices.len(),
            result.source.edges.len(),
            result.source.faces.len()
        ),
        (7, 9, 3)
    );
    assert_eq!(
        result
            .removed_edges
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>(),
        incident
    );
    for e in &result.source.edges {
        assert!(before.edges.contains(e));
    }
    for v in &result.source.vertices {
        assert!(before.vertices.contains(v));
    }
    for f in &result.source.faces {
        assert!(before.faces.contains(f));
        assert!(!dependent.contains(&f.id));
    }
    assert!(
        result
            .evolution
            .deleted
            .contains(&target(Kind::Vertex, vertex))
    );
    assert!(result.primary_faces.is_empty());
}
#[test]
fn generic_edge_request_keeps_original_heal_but_explicit_face_cannot_resurrect() {
    let (before, edges) = closed(&mut allocator());
    let mut a = 0;
    let mut b = 0;
    let old = erase_body_edges(&before, &[&edges[0]], Default::default(), &mut || {
        a += 1;
        format!("same-{a}")
    })
    .unwrap();
    let new = erase_body_elements(
        &before,
        &[target(Kind::Edge, &edges[0])],
        Default::default(),
        &mut || {
            b += 1;
            format!("same-{b}")
        },
    )
    .unwrap();
    assert_eq!(old.source, new.source);
    assert_eq!(old.evolution, new.evolution);
    assert_eq!(a, b);
    let face = before
        .faces
        .iter()
        .find(|f| {
            core::iter::once(&f.outer_loop)
                .chain(&f.inner_loops)
                .any(|l| {
                    before
                        .loops
                        .iter()
                        .find(|q| &q.id == l)
                        .unwrap()
                        .edges
                        .iter()
                        .any(|e| e.edge_id == edges[0])
                })
        })
        .unwrap();
    let result = apply(
        &before,
        &[
            target(Kind::Face, &face.id),
            target(Kind::Edge, &edges[0]),
            target(Kind::Face, &face.id),
        ],
    );
    assert!(!result.source.faces.iter().any(|f| f.id == face.id));
    assert!(
        result.primary_faces.is_empty(),
        "显式退役Face不得作为合面成员重生"
    );
    assert!(
        result
            .evolution
            .deleted
            .contains(&target(Kind::Face, &face.id))
    );
}
#[test]
fn bad_reference_empty_and_budget_fail_before_persistent_ids() {
    let (before, face) = unit(&mut allocator());
    let original = before.clone();
    let valid = target(Kind::Face, &face);
    let bad = target(Kind::Vertex, &face);
    for (selected, budget) in [
        (vec![], DirectBodyElementEraseBudget::default()),
        (vec![bad], DirectBodyElementEraseBudget::default()),
        (
            vec![valid.clone()],
            DirectBodyElementEraseBudget {
                max_source_elements: 0,
                ..Default::default()
            },
        ),
        (
            vec![valid],
            DirectBodyElementEraseBudget {
                max_selected_elements: 0,
                ..Default::default()
            },
        ),
    ] {
        assert!(
            erase_body_elements(&before, &selected, budget, &mut || panic!("拒绝不得分配ID"))
                .is_err()
        );
        assert_eq!(before, original);
    }
}

#[test]
fn analytic_curved_face_is_deleted_as_face_while_all_native_edges_remain() {
    let mut allocate = allocator();
    let cap = create_planar_circle(
        PlanarCircleRequest {
            plane: plane(),
            center: [0., 0.],
            radius: 1.,
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let before = extrude_open_face(&cap, &cap.faces[0].id, 2., &mut allocate)
        .unwrap()
        .source;
    let side = before
        .faces
        .iter()
        .find(|f| matches!(f.surface, DirectBodyFaceSurface::CurveExtrusion { .. }))
        .unwrap();
    let result = apply(&before, &[target(Kind::Face, &side.id)]);
    assert_eq!(result.source.faces.len(), before.faces.len() - 1);
    assert_eq!(result.source.edges, before.edges);
    assert_eq!(result.source.vertices, before.vertices);
    assert_eq!(result.source.analytic_curves, before.analytic_curves);
    assert!(
        result
            .evolution
            .deleted
            .contains(&target(Kind::Face, &side.id))
    );
    assert!(result.primary_faces.is_empty());
}
