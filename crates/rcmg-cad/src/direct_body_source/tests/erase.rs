//! 真Line闭圈的擦除/重闭圈；独立长度、面积和体积oracle，不调用演示Euler。
use super::*;
#[cfg(feature = "std")]
use alloc::collections::BTreeSet;
mod elements;
mod general;
mod measurement;
mod outer;
mod preservation;
use measurement::volume;
const RING: [[f32; 2]; 4] = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
fn unit(allocate: &mut impl FnMut() -> String) -> (DirectBodySource, String) {
    let face = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1e-5,
        },
        allocate,
    )
    .unwrap();
    let body = extrude_open_face(&face, &face.faces[0].id, 1., allocate).unwrap();
    (body.source, body.primary_face)
}
fn draw(
    s: &DirectBodySource,
    face: &str,
    a: [f32; 2],
    b: [f32; 2],
    allocate: &mut impl FnMut() -> String,
) -> DirectBodyLineChange {
    match insert_planar_face_line(s, face, a, b, Default::default(), allocate).unwrap() {
        DirectBodyLineEditResult::Changed(c) => *c,
        DirectBodyLineEditResult::NoOp => panic!("本例必须变化"),
    }
}
fn closed(allocate: &mut impl FnMut() -> String) -> (DirectBodySource, Vec<String>) {
    let (mut source, face) = unit(allocate);
    let mut edges = Vec::new();
    for at in 0..4 {
        let change = draw(&source, &face, RING[at], RING[(at + 1) % 4], allocate);
        edges.extend(change.inserted_edges);
        source = change.source;
    }
    (source, edges)
}

#[test]
fn loose_root_erase_removes_only_selected_edge_and_truly_isolated_vertex_without_ids() {
    let mut allocate = allocator();
    let (base, face) = unit(&mut allocate);
    let a = draw(&base, &face, RING[0], RING[1], &mut allocate);
    let b = draw(&a.source, &face, RING[1], RING[2], &mut allocate);
    let before = b.source.clone();
    let removed = &a.inserted_edges[0];
    let retained = &b.inserted_edges[0];
    let result = erase_body_edges(&before, &[removed], Default::default(), &mut || {
        panic!("散边擦除不生成ID")
    })
    .unwrap();
    assert!(result.primary_face.is_none());
    assert_eq!(
        result.removed_edges.as_slice(),
        core::slice::from_ref(removed)
    );
    assert_eq!(result.source.edges.len(), before.edges.len() - 1);
    assert_eq!(result.source.vertices.len(), before.vertices.len() - 1);
    assert_eq!(result.source.faces, before.faces);
    assert_eq!(
        result.source.edges.iter().find(|e| &e.id == retained),
        before.edges.iter().find(|e| &e.id == retained)
    );
    assert_eq!(before, b.source);
    result.source.to_brep().unwrap();
    near(volume(&result.source), 1.);
}

#[test]
fn closed_ring_erase_one_edge_heals_surface_preserves_other_edges_then_redraws_and_pulls() {
    let mut allocate = allocator();
    let (before, edges) = closed(&mut allocate);
    let result =
        erase_body_edges(&before, &[&edges[0]], Default::default(), &mut allocate).unwrap();
    let face = result.primary_face.as_ref().unwrap();
    assert_eq!(result.source.faces.len(), 6);
    assert_eq!(result.source.solids, before.solids);
    assert_eq!(result.source.shells[0].id, before.shells[0].id);
    assert_eq!(result.source.roots.as_ref().unwrap().len(), 4);
    near(volume(&result.source), 1.);
    assert_eq!(result.evolution.modified.len(), 2);
    for prior in &result.evolution.modified {
        assert_eq!(prior.source.kind, DirectBodyElementKind::Face);
        assert_eq!(
            prior.results,
            vec![DirectBodyElementRef {
                kind: DirectBodyElementKind::Face,
                id: face.clone()
            }]
        );
    }
    for id in &edges[1..] {
        assert_eq!(
            result.source.edges.iter().find(|e| &e.id == id),
            before.edges.iter().find(|e| &e.id == id)
        );
        assert!(
            result
                .source
                .roots
                .as_ref()
                .unwrap()
                .iter()
                .any(|r| r.kind == DirectBodyElementKind::Edge && &r.id == id)
        );
    }
    let again = draw(&result.source, face, RING[0], RING[1], &mut allocate);
    let inner = again.primary_face.unwrap();
    assert_eq!(again.source.faces.len(), 7);
    assert_eq!(again.source.roots.as_ref().unwrap().len(), 1);
    let body = again.source.to_brep().unwrap();
    near(
        crate::exact_face_area::measure_face_area(
            &body.topology,
            rcmg_topo::FaceId(body.index[&inner].index),
            Default::default(),
        )
        .unwrap(),
        0.25,
    );
    let pull = pull_solid_face(&again.source, &inner, 0.5, &mut allocate).unwrap();
    near(volume(&pull.source), 1.125);
}

#[test]
fn all_separator_edges_can_be_erased_in_one_transaction_without_discarding_other_roots() {
    let mut allocate = allocator();
    let (closed, edges) = closed(&mut allocate);
    let face = closed
        .faces
        .iter()
        .find(|f| f.inner_loops.is_empty() && f.plane().unwrap().origin[2] == 1.)
        .unwrap()
        .id
        .clone();
    // 内面的独立短散边不与共享环相交，不能被合面顺便清理。
    let side = draw(&closed, &face, [0.3, 0.3], [0.4, 0.3], &mut allocate);
    let prior = side.source.clone();
    let root = side.inserted_edges[0].clone();
    let references = edges.iter().map(String::as_str).collect::<Vec<_>>();
    let result = erase_body_edges(&prior, &references, Default::default(), &mut allocate).unwrap();
    assert_eq!(result.source.faces.len(), 6);
    near(volume(&result.source), 1.);
    assert_eq!(
        result.source.edges.iter().find(|e| e.id == root),
        prior.edges.iter().find(|e| e.id == root)
    );
    assert_eq!(
        result
            .source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .filter(|r| r.kind == DirectBodyElementKind::Edge)
            .count(),
        1
    );
}

#[test]
fn boundary_and_budget_failures_are_before_allocator_and_original_source_is_unchanged() {
    let mut allocate = allocator();
    let (source, _) = unit(&mut allocate);
    let before = source.clone();
    let opened = erase_body_edges(
        &source,
        &[&source.edges[0].id],
        Default::default(),
        &mut || panic!("普通非共面删边不生成身份"),
    )
    .unwrap();
    assert!(opened.source.solids.is_empty());
    assert_eq!(opened.source.faces.len(), source.faces.len() - 2);
    assert!(!opened.source.shells[0].closed);
    opened.source.to_brep().unwrap();
    assert!(matches!(
        erase_body_edges(&source, &[], Default::default(), &mut || panic!("不能索ID")),
        Err(DirectBodyEraseError::EmptySelection)
    ));
    assert!(matches!(
        erase_body_edges(
            &source,
            &[&source.edges[0].id],
            DirectBodyEraseBudget {
                max_source_elements: 1,
                ..Default::default()
            },
            &mut || panic!("不能索ID")
        ),
        Err(DirectBodyEraseError::Budget)
    ));
    assert_eq!(source, before);
}

#[test]
fn invalid_late_allocator_cannot_publish_healed_source_or_reuse_old_ids() {
    let mut allocate = allocator();
    let (source, edges) = closed(&mut allocate);
    let before = source.clone();
    let mut calls = 0;
    let result = erase_body_edges(&source, &[&edges[0]], Default::default(), &mut || {
        calls += 1;
        source.faces[0].id.clone()
    });
    assert!(matches!(result, Err(DirectBodyEraseError::Source(_))));
    assert_eq!(calls, 1);
    assert_eq!(source, before);
}

#[cfg(feature = "std")]
#[test]
fn healed_source_roundtrips_canonical_author_tables_with_exact_retained_id_set() {
    let mut allocate = allocator();
    let (source, edges) = closed(&mut allocate);
    let result =
        erase_body_edges(&source, &[&edges[0]], Default::default(), &mut allocate).unwrap();
    let data = serde_json::to_vec(&result.source).unwrap();
    let read: DirectBodySource = serde_json::from_slice(&data).unwrap();
    assert_eq!(read, result.source);
    read.to_brep().unwrap();
    let old = source
        .edges
        .iter()
        .filter(|e| e.id != edges[0])
        .map(|e| &e.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        read.edges.iter().map(|e| &e.id).collect::<BTreeSet<_>>(),
        old
    );
}
