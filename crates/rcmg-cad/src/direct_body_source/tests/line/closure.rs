//! 独立解析面积/体积与来源身份；闭圈不能把已画边重造一份。
use super::*;

#[test]
fn four_real_line_commits_reuse_open_edges_then_split_and_pull_exact_quarter_patch() {
    let mut allocate = allocator();
    let (initial, face) = unit(&mut allocate);
    let ring = rectangle(&initial, &face, 0.25);
    scalar_close(volume(&initial), 1.);
    let mut source = initial.clone();
    let mut drawn = Vec::<String>::new();
    let mut snapshots = vec![initial.clone()];
    let mut primary = None;
    for at in 0..4 {
        let before = source.clone();
        let change = draw(&source, &face, ring[at], ring[(at + 1) % 4], &mut allocate);
        assert_eq!(source, before, "输入快照不允许被候选改写");
        assert_eq!(change.inserted_edges.len(), 1);
        for id in &drawn {
            assert_eq!(
                source.edges.iter().find(|e| &e.id == id),
                change.source.edges.iter().find(|e| &e.id == id)
            );
        }
        drawn.extend(change.inserted_edges.iter().cloned());
        assert_eq!(
            change.source.version,
            NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION
        );
        change.source.to_brep().unwrap();
        if at < 3 {
            assert!(change.primary_face.is_none());
            assert_eq!(change.source.faces, initial.faces);
            assert_eq!(change.source.edges.len(), initial.edges.len() + at + 1);
            assert_eq!(
                change.source.vertices.len(),
                initial.vertices.len() + at + 2
            );
            assert_eq!(
                change
                    .source
                    .roots
                    .as_ref()
                    .unwrap()
                    .iter()
                    .filter(|r| r.kind == DirectBodyElementKind::Edge)
                    .count(),
                at + 1
            );
        } else {
            assert!(change.primary_face.is_some());
            assert_eq!(change.source.vertices.len(), initial.vertices.len() + 4);
            assert_eq!(change.source.faces.len(), initial.faces.len() + 1);
            assert_eq!(change.source.roots.as_ref().unwrap().len(), 1);
            assert_eq!(change.evolution.modified.len(), 1);
            assert_eq!(change.evolution.modified[0].source.id, face);
            assert_eq!(change.evolution.modified[0].results.len(), 2);
            primary = change.primary_face;
        }
        source = change.source;
        snapshots.push(source.clone());
    }
    for pair in drawn.windows(2) {
        let a = source.edges.iter().find(|e| e.id == pair[0]).unwrap();
        let b = source.edges.iter().find(|e| e.id == pair[1]).unwrap();
        assert_eq!(a.end_vertex, b.start_vertex);
    }
    scalar_close(area(&source, primary.as_deref().unwrap()), 0.25);
    scalar_close(volume(&source), 1.);
    let pulled = pull_solid_face(&source, primary.as_deref().unwrap(), 0.5, &mut allocate).unwrap();
    scalar_close(volume(&pulled.source), 1.125);
    assert_eq!(pulled.source.solids[0].id, initial.solids[0].id);
    // 这里只验证宿主Undo/Redo所需的纯源快照；没有冒充运行Service历史。
    let redo = pulled.source.clone();
    let undo_closed = snapshots[4].clone();
    let undo_open = snapshots[2].clone();
    assert_eq!(undo_closed, source);
    assert_eq!(undo_open.edges.len(), initial.edges.len() + 2);
    scalar_close(volume(&redo), 1.125);
    assert_eq!(snapshots[0], initial);
}

#[test]
fn reversed_line_winding_keeps_real_face_area_and_original_solid_volume() {
    let mut allocate = allocator();
    let (mut source, face) = unit(&mut allocate);
    let mut ring = rectangle(&source, &face, 0.25);
    ring.reverse();
    let mut cap = None;
    for at in 0..4 {
        let change = draw(&source, &face, ring[at], ring[(at + 1) % 4], &mut allocate);
        cap = change.primary_face;
        source = change.source;
    }
    scalar_close(area(&source, cap.as_deref().unwrap()), 0.25);
    scalar_close(volume(&source), 1.);
    let pulled = pull_solid_face(&source, cap.as_deref().unwrap(), 0.5, &mut allocate).unwrap();
    scalar_close(volume(&pulled.source), 1.125);
}

#[test]
fn exact_forward_and_reverse_duplicates_are_noop_before_any_persistent_id_request() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    let ring = rectangle(&source, &face, 0.25);
    let first = draw(&source, &face, ring[0], ring[1], &mut allocate).source;
    let frozen = first.clone();
    for pair in [[ring[0], ring[1]], [ring[1], ring[0]]] {
        let result = insert_planar_face_line(
            &first,
            &face,
            pair[0],
            pair[1],
            DirectBodyLineBudget::default(),
            &mut || panic!("NoOp不允许索要持久ID"),
        )
        .unwrap();
        assert!(matches!(result, DirectBodyLineEditResult::NoOp));
        assert_eq!(first, frozen);
    }
}

#[test]
fn another_open_component_survives_a_closed_loop_and_scoped_pull_preserves_it() {
    let mut allocate = allocator();
    let (initial, face) = unit(&mut allocate);
    let side = draw(&initial, &face, [0.05, 0.05], [0.15, 0.05], &mut allocate);
    let old_edge = side.inserted_edges[0].clone();
    let mut source = side.source;
    let ring = rectangle(&initial, &face, 0.25);
    let mut cap = None;
    for at in 0..4 {
        let change = draw(&source, &face, ring[at], ring[(at + 1) % 4], &mut allocate);
        cap = change.primary_face;
        source = change.source;
    }
    assert!(source.edges.iter().any(|edge| edge.id == old_edge));
    assert!(
        source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .any(|root| root.id == old_edge)
    );
    let wire = source
        .edges
        .iter()
        .find(|e| e.id == old_edge)
        .unwrap()
        .clone();
    let frozen = source.clone();
    let edit = pull_solid_face(&source, cap.as_deref().unwrap(), 0.5, &mut allocate).unwrap();
    assert_eq!(
        edit.source.edges.iter().find(|e| e.id == old_edge),
        Some(&wire)
    );
    assert_eq!(source, frozen);
    let decoded = edit.source.to_brep().unwrap();
    let component = rcmg_topo::extract_exact_brep_from_roots(
        &decoded.topology,
        &[rcmg_topo::ExactTopologyEntity::Solid(0)],
        rcmg_topo::exact_validation::ExactBRepRootPolicy::AllowClosedShellRoots,
        100000,
    )
    .unwrap();
    let audit = crate::audit_exact_solid(
        &component.topology,
        crate::ExactSolidAuditOptions::for_feature_result(&component.topology),
    );
    assert!(audit.is_valid(), "{:?}", audit.issues);
    scalar_close(audit.mass_properties.unwrap().volume, 1.125);
}

#[test]
fn already_drawn_native_trim_is_preserved_when_the_existing_edges_form_a_face() {
    let mut allocate = allocator();
    let (initial, face) = unit(&mut allocate);
    let ring = rectangle(&initial, &face, 0.25);
    let first = draw(&initial, &face, ring[0], ring[1], &mut allocate);
    let first_id = first.inserted_edges[0].clone();
    let mut source = first.source;
    reparameterize_line_two_to_four(&mut source, &first_id);
    let native = source
        .edges
        .iter()
        .find(|e| e.id == first_id)
        .unwrap()
        .clone();
    let mut cap = None;
    for at in 1..4 {
        let change = draw(&source, &face, ring[at], ring[(at + 1) % 4], &mut allocate);
        cap = change.primary_face;
        source = change.source;
    }
    assert_eq!(
        source.edges.iter().find(|e| e.id == first_id),
        Some(&native)
    );
    scalar_close(area(&source, cap.as_deref().unwrap()), 0.25);
    scalar_close(volume(&source), 1.);
}

#[test]
fn open_face_line_closure_reuses_the_same_open_shell_and_original_local_pull() {
    let mut allocate = allocator();
    let mut source = unit_face(&mut allocate);
    let face = source.faces[0].id.clone();
    let shell = source.shells[0].id.clone();
    let ring = rectangle(&source, &face, 0.25);
    let mut cap = None;
    for at in 0..4 {
        let change = draw(&source, &face, ring[at], ring[(at + 1) % 4], &mut allocate);
        cap = change.primary_face;
        source = change.source;
    }
    assert_eq!(source.shells[0].id, shell);
    assert!(!source.shells[0].closed && source.solids.is_empty());
    assert_eq!(source.faces.len(), 2);
    scalar_close(area(&source, cap.as_deref().unwrap()), 0.25);
    let pulled =
        pull_open_shell_face(&source, cap.as_deref().unwrap(), 0.5, &mut allocate).unwrap();
    pulled.source.to_brep().unwrap();
    assert_eq!(pulled.source.shells[0].id, shell);
    assert!(!pulled.source.shells[0].closed && pulled.source.solids.is_empty());
    scalar_close(area(&pulled.source, &pulled.primary_face), 0.25);
}

#[test]
fn translated_mirrored_skew_plane_uses_original_uv_axes_and_physical_area_volume() {
    let mut allocate = allocator();
    let base = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [10., 20., 30.],
                u_axis: [-2., 0., 0.],
                v_axis: [1., 3., 0.],
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let body = extrude_open_face(&base, &base.faces[0].id, 1., &mut allocate).unwrap();
    let face = body.primary_face;
    let ring = rectangle(&body.source, &face, 0.25);
    let mut source = body.source;
    scalar_close(volume(&source), 6.);
    let mut cap = None;
    for at in 0..4 {
        let change = draw(&source, &face, ring[at], ring[(at + 1) % 4], &mut allocate);
        cap = change.primary_face;
        source = change.source;
    }
    // 原U×V长度6；四分之一参数域的物理面积1.5，外拉.5应增加体积.75。
    scalar_close(area(&source, cap.as_deref().unwrap()), 1.5);
    let pulled = pull_solid_face(&source, cap.as_deref().unwrap(), 0.5, &mut allocate).unwrap();
    scalar_close(volume(&pulled.source), 6.75);
}
