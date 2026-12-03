//! v3无关解析表保真与全源显式预算负控。
use super::*;

#[path = "signed_mixed.rs"]
mod signed_mixed;

#[test]
fn unrelated_native_circle_keeps_supports_trim_pcurves_and_ids() {
    let base = face(0.);
    let tail = counts(&base);
    let disk = create_planar_circle(
        PlanarCircleRequest {
            plane: DirectBodyPlane {
                origin: [8., 0., 0.],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            center: [0., 0.],
            radius: 0.5,
            tolerance: 1e-5,
        },
        &mut allocator("circle"),
    )
    .unwrap();
    let mut topology = base.to_brep().unwrap().topology;
    append_brep(&mut topology, &disk.to_brep().unwrap().topology);
    let source =
        DirectBodySource::from_analytic_brep(&topology, base.tolerance, &mut allocator("v3"))
            .unwrap();
    let supports = source.analytic_curves.clone();
    let edit =
        pull_direct_body_face(&source, &source.faces[0].id, 0.5, &mut allocator("edit")).unwrap();
    assert_eq!(edit.source.version, 3);
    assert_eq!(edit.source.analytic_curves, supports);
    preserved_tail(&source, &edit.source, tail);
}

#[test]
fn entire_mixed_input_budget_is_checked_before_geometry_and_persistent_allocation() {
    let base = face(0.);
    let decoded = base.to_brep().unwrap();
    let mut topology = decoded.topology;
    let mut roots = decoded.roots;
    for _ in 0..50_000 {
        roots.push(E::Vertex(topology.add_vertex(XYZ::new(20., 0., 0.))));
    }
    let source = DirectBodySource::from_brep_with_roots(
        &topology,
        base.tolerance,
        &roots,
        &mut allocator("large"),
    )
    .unwrap();
    let frozen = source.clone();
    let mut calls = 0;
    let error = pull_direct_body_face(&source, &source.faces[0].id, 1., &mut || {
        calls += 1;
        format!("unexpected_{calls}")
    })
    .unwrap_err();
    assert!(
        matches!(error,DirectBodySourceError::SurfaceWork(ref e) if matches!(**e,rcmg_topo::ExactCompactionError::Budget))
    );
    assert_eq!(calls, 0);
    assert_eq!(source, frozen);
}

#[test]
fn bare_face_root_and_face_plus_wire_use_real_face_identity_without_persistent_wrapper() {
    for wire in [false, true] {
        let base = face(0.);
        let mut topology = base.to_brep().unwrap().topology;
        topology.shells.clear();
        let mut roots = vec![E::Face(rcmg_topo::FaceId(0))];
        if wire {
            let a = topology.add_vertex(XYZ::new(8., 0., 0.));
            let b = topology.add_vertex(XYZ::new(9., 0., 0.));
            roots.push(E::Edge(topology.add_edge(
                a,
                b,
                CurveGeometry::Line {
                    start: topology.vertices[a.0].point,
                    end: topology.vertices[b.0].point,
                },
                (0., 1.),
            )));
        }
        let source = DirectBodySource::from_brep_with_roots(
            &topology,
            base.tolerance,
            &roots,
            &mut allocator("bare"),
        )
        .unwrap();
        let frozen = source.clone();
        let decoded = source.to_brep().unwrap();
        assert!(
            decoded.surface_edit_scope().is_err(),
            "旧完整源防丢门不得删除"
        );
        decoded
            .certify_surface_face_pull(rcmg_topo::FaceId(0), source.tolerance)
            .unwrap();
        let edit = pull_direct_body_face(
            &source,
            &source.faces[0].id,
            0.5,
            &mut allocator("face_root"),
        )
        .unwrap();
        edit.source.to_brep().unwrap();
        assert_eq!(edit.source.solids.len(), 1);
        assert_eq!(source, frozen);
        if wire {
            assert_eq!(
                edit.source
                    .edges
                    .iter()
                    .find(|e| e.id == source.edges.last().unwrap().id),
                source.edges.last()
            );
        }
        assert!(
            edit.evolution
                .modified
                .iter()
                .all(|r| decoded.index.contains_key(&r.source.id))
        );
        assert!(
            edit.source
                .roots
                .as_ref()
                .unwrap()
                .iter()
                .all(|r| !matches!(r.kind, DirectBodyElementKind::Face))
        );
    }
}

#[test]
fn first_extrusion_keeps_shared_base_vertex_identity_original_tolerance_and_wire_connection() {
    let (mut source, _) = fixture(false, false, true);
    source.vertices[0].tolerance = 0.000123;
    source.to_brep().unwrap();
    let vertex = source.vertices[0].clone();
    let wire = source.edges.last().unwrap().clone();
    let frozen = source.clone();
    let edit = pull_direct_body_face(
        &source,
        &source.faces[0].id,
        0.5,
        &mut allocator("connected"),
    )
    .unwrap();
    assert_eq!(
        edit.source.vertices.iter().find(|v| v.id == vertex.id),
        Some(&vertex)
    );
    assert_eq!(
        edit.source
            .vertices
            .iter()
            .filter(|v| v.id == vertex.id)
            .count(),
        1
    );
    assert_eq!(
        edit.source.edges.iter().find(|e| e.id == wire.id),
        Some(&wire)
    );
    assert!(
        edit.source
            .edges
            .iter()
            .filter(
                |e| e.id != wire.id && (e.start_vertex == vertex.id || e.end_vertex == vertex.id)
            )
            .count()
            >= 3
    );
    assert_eq!(
        edit.evolution.resolve(&DirectBodyElementRef {
            kind: DirectBodyElementKind::Vertex,
            id: vertex.id
        }),
        DirectBodyReferenceResolution::Unchanged
    );
    assert_eq!(source, frozen);
    edit.source.to_brep().unwrap();
}

#[test]
fn actual_os03_attached_wire_survives_first_face_extrusion_without_detached_coincident_vertices() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../fixtures/direct_line_actual_os03_erased.json"
    ))
    .unwrap();
    let wire = source
        .edges
        .iter()
        .find(|e| e.id == "body_b74cb953-f342-4edd-816d-7c7ae317cc55")
        .unwrap()
        .clone();
    let endpoints = source
        .vertices
        .iter()
        .filter(|v| v.id == wire.start_vertex || v.id == wire.end_vertex)
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(endpoints.len(), 2);
    let frozen = source.clone();
    let edit = pull_direct_body_face(
        &source,
        &source.faces[0].id,
        0.5,
        &mut allocator("actual_connected"),
    )
    .unwrap();
    assert_eq!(
        edit.source.edges.iter().find(|e| e.id == wire.id),
        Some(&wire)
    );
    for v in endpoints {
        assert_eq!(edit.source.vertices.iter().find(|n| n.id == v.id), Some(&v));
    }
    assert_eq!(source, frozen);
    edit.source.to_brep().unwrap();
}
