//! 非dyadic只准真实相交及原世界预算；真实Source/BatchSplit/后笔和原分面。
use super::*;

pub(super) fn ordinary_t_and_x() {
    for reverse in [false, true] {
        for t in [false, true] {
            let mut allocate = allocator();
            let (source, face) = unit(&mut allocate);
            let first = draw(&source, &face, [0.2, 0.5], [0.8, 0.5], &mut allocate);
            let previous = first.source;
            let frozen = previous.clone();
            let mut pair = [[0.5, 0.2], if t { [0.5, 0.5] } else { [0.5, 0.8] }];
            if reverse {
                pair.reverse();
            }
            let change = draw(&previous, &face, pair[0], pair[1], &mut allocate);
            assert_eq!(previous, frozen);
            assert!(change.primary_face.is_none());
            let point = change
                .source
                .vertices
                .iter()
                .find(|v| v.position == [0.5, 0.5, 1.])
                .unwrap();
            assert_eq!(
                change
                    .source
                    .edges
                    .iter()
                    .filter(|e| e.start_vertex == point.id || e.end_vertex == point.id)
                    .count(),
                if t { 3 } else { 4 }
            );
            assert_eq!(
                &change.source.vertices[..previous.vertices.len()],
                previous.vertices
            );
            assert_eq!(change.evolution.modified.len(), 1);
            change.source.to_brep().unwrap();
            change
                .source
                .check_planar_face_line_context(&face, Default::default())
                .unwrap();
        }
    }
}

fn sheet(scale: f32, allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [scale, 0., 0.],
                v_axis: [0., scale, 0.],
            },
            outer: &[[0., 0.], [4., 0.], [4., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        allocate,
    )
    .unwrap()
}

fn native(source: &mut DirectBodySource, id: &str) {
    reparameterize_line_two_to_four(source, id);
}

#[test]
fn bounded_native_intersection_reopens_context_preserves_old_precision_and_accepts_next_stroke() {
    for scale in [1., 128.] {
        for reverse in [false, true] {
            let mut allocate = allocator();
            let source = sheet(scale, &mut allocate);
            let face = source.faces[0].id.clone();
            let mut pair = [[0.5, 1.], [2., 1.]];
            if reverse {
                pair.reverse();
            }
            let first = draw(&source, &face, pair[0], pair[1], &mut allocate);
            let mut previous = first.source;
            native(&mut previous, &first.inserted_edges[0]);
            let old = previous.clone();
            let hit = draw(&previous, &face, [0.75, 0.75], [0.75, 1.25], &mut allocate);
            assert_eq!(previous, old);
            assert_eq!(&hit.source.vertices[..old.vertices.len()], old.vertices);
            let vertex = hit
                .source
                .vertices
                .iter()
                .find(|v| v.position == [0.75 * scale, scale, 0.])
                .unwrap();
            assert_eq!(vertex.tolerance.to_bits(), previous.tolerance.to_bits());
            assert_eq!(
                hit.source
                    .edges
                    .iter()
                    .filter(|e| e.start_vertex == vertex.id || e.end_vertex == vertex.id)
                    .count(),
                4
            );
            let native_ranges = hit
                .source
                .edges
                .iter()
                .filter(|e| e.parameter_range[0] >= 2.)
                .map(|e| e.parameter_range)
                .collect::<Vec<_>>();
            assert_eq!(native_ranges.len(), 2);
            assert!(native_ranges.iter().all(|r| r[0] < r[1]));
            hit.source
                .check_planar_face_line_context(&face, Default::default())
                .unwrap();
            let next = draw(&hit.source, &face, [2.5, 0.25], [3.5, 0.25], &mut allocate);
            assert_eq!(next.source.edges.len(), hit.source.edges.len() + 1);
            assert_eq!(
                &next.source.vertices[..hit.source.vertices.len()],
                hit.source.vertices
            );
            next.source.to_brep().unwrap();
            #[cfg(feature = "std")]
            {
                let data = serde_json::to_vec(&next.source).unwrap();
                let reopened: DirectBodySource = serde_json::from_slice(&data).unwrap();
                assert_eq!(reopened, next.source);
                reopened
                    .check_planar_face_line_context(&face, Default::default())
                    .unwrap();
            }
        }
    }
}

#[test]
fn true_intersection_exceeding_native_world_budget_rejects_before_ids() {
    let mut allocate = allocator();
    let source = sheet(1024., &mut allocate);
    let face = source.faces[0].id.clone();
    let first = draw(&source, &face, [0.5, 1.], [2., 1.], &mut allocate);
    let mut previous = first.source;
    native(&mut previous, &first.inserted_edges[0]);
    let old = previous.clone();
    let error = insert_planar_face_line(
        &previous,
        &face,
        [0.75, 0.75],
        [0.75, 1.25],
        Default::default(),
        &mut || panic!("超原世界预算不能索要ID"),
    )
    .unwrap_err();
    assert!(
        matches!(error, DirectBodyLineError::UncertifiedJunction),
        "{error:?}"
    );
    assert_eq!(previous, old);
}

#[test]
fn three_new_incident_sources_are_typed_rejected_without_identity_allocation() {
    let mut allocate = allocator();
    let initial = unit_face(&mut allocate);
    let mut topology = initial.to_brep().unwrap().topology;
    for pair in [[[0.2, 0.5], [0.8, 0.5]], [[0.5, 0.2], [0.5, 0.8]]] {
        let ids = pair.map(|p| topology.add_vertex(rcmg_core::XYZ::new(p[0], p[1], 0.)));
        topology.add_edge(
            ids[0],
            ids[1],
            rcmg_topo::CurveGeometry::Line {
                start: rcmg_core::XYZ::new(pair[0][0], pair[0][1], 0.),
                end: rcmg_core::XYZ::new(pair[1][0], pair[1][1], 0.),
            },
            (0., 1.),
        );
    }
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots(&topology).unwrap();
    let source = DirectBodySource::from_brep_with_roots(
        &topology,
        initial.tolerance,
        roots.roots(),
        &mut allocate,
    )
    .unwrap();
    let face = source.faces[0].id.clone();
    let frozen = source.clone();
    let error = insert_planar_face_line(
        &source,
        &face,
        [0.25, 0.25],
        [0.75, 0.75],
        Default::default(),
        &mut || panic!("三条新来源共点未签资格，不能索要ID"),
    )
    .unwrap_err();
    assert!(
        matches!(error, DirectBodyLineError::UncertifiedJunction),
        "{error:?}"
    );
    assert_eq!(source, frozen);
}

#[test]
fn nondyadic_patch_crossing_splits_real_closed_face_without_replacing_old_boundary() {
    let mut allocate = allocator();
    let mut source = sheet(1., &mut allocate);
    let face = source.faces[0].id.clone();
    let ring = [[0.75, 0.75], [1.25, 0.75], [1.25, 1.25], [0.75, 1.25]];
    let mut outer = String::new();
    let mut inner = String::new();
    for at in 0..4 {
        let change = draw(&source, &face, ring[at], ring[(at + 1) % 4], &mut allocate);
        if let Some(id) = change.primary_face {
            inner = id;
            outer = change.evolution.modified[0]
                .results
                .iter()
                .find(|item| item.id != inner)
                .unwrap()
                .id
                .clone();
        }
        source = change.source;
    }
    scalar_close(area(&source, &inner), 0.25);
    let before = source.clone();
    let change = draw(&source, &outer, [0.5, 1.], [1.8, 1.], &mut allocate);
    assert_eq!(source, before);
    assert_eq!(change.inserted_edges.len(), 3);
    assert_eq!(change.source.faces.len(), 3);
    assert!(change.primary_face.is_none());
    let faces = &change
        .evolution
        .modified
        .iter()
        .find(|e| e.source.id == inner)
        .unwrap()
        .results;
    assert_eq!(faces.len(), 2);
    for item in faces {
        scalar_close(area(&change.source, &item.id), 0.125);
    }
    scalar_close(area(&change.source, &outer), 7.75);
    assert_eq!(
        &change.source.vertices[..source.vertices.len()],
        source.vertices
    );
    change.source.to_brep().unwrap();
    change
        .source
        .check_planar_face_line_context(&outer, Default::default())
        .unwrap();
}
