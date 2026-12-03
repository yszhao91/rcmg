//! 原失败Cube同数据对照公共Face入口，端点资格不得扩大成穿墙或非member接触。
use super::*;
use crate::direct_body_source::*;
use alloc::format;
fn cube() -> (DirectBodySource, FaceId, FaceId) {
    let mut n = 0;
    let mut ids = || {
        n += 1;
        format!("contact_cube_{n}")
    };
    let base = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut ids,
    )
    .unwrap();
    let source = extrude_open_face(&base, &base.faces[0].id, 1., &mut ids)
        .unwrap()
        .source;
    let decoded = source.to_brep().unwrap();
    let find = |coordinate: usize, value: f32| {
        decoded
            .topology
            .faces
            .iter()
            .find(|f| {
                let SurfaceGeometry::Plane(p) = f.surface else {
                    return false;
                };
                xyz(p.origin)[coordinate] == value
                    && xyz(p.u_axis)[coordinate] == 0.
                    && xyz(p.v_axis)[coordinate] == 0.
            })
            .unwrap()
            .id
    };
    let top = find(2, 1.);
    let side = find(0, 0.);
    (source, top, side)
}
#[test]
fn original_cube_boundary_endpoint_matches_face_api_and_updates_both_face_occurrences() {
    let (source, top, side) = cube();
    let before = serde_json::to_vec(&source).unwrap();
    let mut n = 0;
    let DirectBodyLineEditResult::Changed(baseline) = insert_planar_face_line(
        &source,
        &source.faces[top.0].id,
        [0., 0.5],
        [0.5, 0.5],
        DirectBodyLineBudget::default(),
        &mut || {
            n += 1;
            format!("baseline_{n}")
        },
    )
    .unwrap() else {
        panic!("原Face能力")
    };
    let mut calls = 0;
    let DirectBodyLineEditResult::Changed(change) = insert_spatial_line(
        &source,
        DirectBodySpatialLineRequest {
            points: [[0., 0.5, 1.], [0.5, 0.5, 1.]],
            endpoint_references: [None, None],
            endpoint_parameters: [None, None],
            budget: DirectBodyLineBudget::default(),
        },
        &mut || {
            calls += 1;
            format!("actual_contact_{calls}")
        },
    )
    .unwrap() else {
        panic!("真实端点分割")
    };
    assert!(calls > 0);
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (10, 14, 6)
    );
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (
            baseline.source.vertices.len(),
            baseline.source.edges.len(),
            baseline.source.faces.len()
        )
    );
    for old in &source.vertices {
        assert!(change.source.vertices.contains(old));
    }
    let roots = change.source.roots.as_ref().unwrap();
    let old_roots = source.roots.as_ref().unwrap();
    assert_eq!(roots.len(), old_roots.len() + 1);
    assert!(old_roots.iter().all(|r| roots.contains(r)));
    assert_eq!(change.inserted_edges.len(), 1);
    assert!(
        roots
            .iter()
            .any(|r| r.kind == DirectBodyElementKind::Edge && r.id == change.inserted_edges[0])
    );
    assert_eq!(change.source.shells, source.shells);
    assert_eq!(change.source.solids, source.solids);
    let split = change
        .evolution
        .modified
        .iter()
        .filter(|m| m.source.kind == DirectBodyElementKind::Edge)
        .collect::<alloc::vec::Vec<_>>();
    assert_eq!(split.len(), 1);
    assert_eq!(split[0].results.len(), 2);
    for old in &source.edges {
        if old.id != split[0].source.id {
            assert!(change.source.edges.contains(old));
        }
    }
    let t = change.source.to_brep().unwrap().topology;
    for child in &split[0].results {
        let edge = change
            .source
            .edges
            .iter()
            .position(|e| e.id == child.id)
            .unwrap();
        let uses = t
            .pcurves
            .iter()
            .filter(|p| p.edge_id.0 == edge)
            .collect::<alloc::vec::Vec<_>>();
        assert_eq!(uses.len(), 2);
        for parent in [top, side] {
            let id = &source.faces[parent.0].id;
            let current = change
                .source
                .faces
                .iter()
                .position(|f| &f.id == id)
                .unwrap();
            assert!(uses.iter().any(|p| p.face_id.0 == current));
        }
    }
    let bytes = serde_json::to_vec(&change.source).unwrap();
    let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    read.to_brep().unwrap();
    assert_eq!(serde_json::to_vec(&read).unwrap(), bytes);
}
#[test]
fn crossing_contained_and_nonmember_face_interior_do_not_get_endpoint_admission() {
    let (source, top, side) = cube();
    let d = source.to_brep().unwrap();
    let SurfaceGeometry::Plane(plane) = d.topology.faces[top.0].surface else {
        panic!()
    };
    let group = members::collect(&d, plane).unwrap();
    let p = |a: [f32; 3]| XYZ::new(a[0], a[1], a[2]);
    assert!(endpoint_only(&d, side, &group, [[0., 0.5, 1.], [0.5, 0.5, 1.]].map(p)).unwrap());
    for points in [
        [[-0.5, 0.5, 1.], [0.5, 0.5, 1.]],
        [[0., 0.25, 1.], [0., 0.75, 1.]],
    ] {
        assert!(!endpoint_only(&d, side, &group, points.map(p)).unwrap());
    }
    // 此工作Plane在Cube壁内部截过，原Top member边不能冒成Face内部点的来源。
    let middle = rcmg_surface::PlaneSurface {
        origin: p([0., 0., 0.5]),
        u_axis: p([1., 0., 0.]),
        v_axis: p([0., 1., 0.]),
    };
    let group = members::collect(&d, middle).unwrap();
    assert!(!endpoint_only(&d, side, &group, [[0., 0.5, 0.5], [0.5, 0.5, 0.5]].map(p)).unwrap());
}
