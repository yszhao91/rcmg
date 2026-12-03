//! 区域候选独立审查反例；公共作者入口、原数据/稳定身份，不复制业务算法。
#![cfg(feature = "std")]
use rcmg_cad::api::kernel::topology::append_brep;
use rcmg_cad::api::modeling::direct::*;
use rcmg_topo::{BRepTopology, ExactTopologyEntity as E};

fn allocate(prefix: &str) -> impl FnMut() -> String + '_ {
    let mut serial = 0;
    move || {
        serial += 1;
        format!("{prefix}_{serial}")
    }
}
fn plane() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [3., 5., 7.],
        u_axis: [1., 0., 0.5],
        v_axis: [0., 1., 0.25],
    }
}
fn xy() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
fn face(plane: DirectBodyPlane, allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane,
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        allocate,
    )
    .unwrap()
}
fn changed(result: DirectBodyLineEditResult) -> DirectBodyLineChange {
    match result {
        DirectBodyLineEditResult::Changed(c) => *c,
        _ => panic!("本笔必须真实发布"),
    }
}
fn root_stroke(
    source: &DirectBodySource,
    plane: DirectBodyPlane,
    start: [f32; 2],
    end: [f32; 2],
    allocate: &mut impl FnMut() -> String,
) -> DirectBodyLineChange {
    changed(
        insert_planar_root_line(
            source,
            DirectBodyRootLineRequest {
                plane,
                start,
                end,
                endpoint_vertices: [None, None],
            },
            DirectBodyLineBudget::default(),
            allocate,
        )
        .unwrap(),
    )
}

#[test]
fn own_root_native_rounding_does_not_silently_remove_the_just_committed_edge_from_scope() {
    let mut allocate = allocate("root");
    let empty =
        DirectBodySource::from_brep_with_roots(&BRepTopology::new(), 1e-5, &[], &mut allocate)
            .unwrap();
    let change = root_stroke(&empty, plane(), [0., 0.], [0.3, 0.7], &mut allocate);
    change.source.to_brep().unwrap();
    let scope = change
        .source
        .planar_root_line_scope(plane(), DirectBodyLineBudget::default())
        .unwrap();
    for edge in &change.inserted_edges {
        assert!(
            scope.edges.iter().any(|item| &item.edge_id == edge),
            "原生散线不应被静默排除:{edge}"
        );
    }
    for vertex in &change.endpoint_vertices {
        assert!(
            scope.vertices.iter().any(|v| v.vertex_id == *vertex),
            "真实端点身份必须可继续使用:{vertex}"
        );
    }
}

#[test]
fn own_face_native_rounding_does_not_drop_the_new_loose_line_or_its_endpoint_ids() {
    let mut allocate = allocate("face");
    let source = face(plane(), &mut allocate);
    let selected = source.faces[0].id.clone();
    let change = changed(
        insert_planar_face_line(
            &source,
            &selected,
            [0.3, 0.7],
            [0.8, 0.7],
            DirectBodyLineBudget::default(),
            &mut allocate,
        )
        .unwrap(),
    );
    change.source.to_brep().unwrap();
    let scope = change
        .source
        .planar_face_line_scope(&selected, DirectBodyLineBudget::default())
        .unwrap();
    for edge in &change.inserted_edges {
        assert!(
            scope.edges.iter().any(|item| &item.edge_id == edge),
            "原Face内刚绘制的散线被漏投影:{edge}"
        );
    }
    for vertex in &change.endpoint_vertices {
        assert!(scope.vertices.iter().any(|v| v.vertex_id == *vertex));
    }
}

#[test]
fn closed_region_sharing_a_real_edge_extends_the_same_shell_instead_of_creating_two_edge_sharing_roots()
 {
    let mut allocate = allocate("adjacent");
    let mut source = face(xy(), &mut allocate);
    let shell = source.shells[0].id.clone();
    for pair in [[2., 0.], [4., 0.], [4., 2.], [2., 2.]].windows(2) {
        source = root_stroke(&source, xy(), pair[0], pair[1], &mut allocate).source;
    }
    source.to_brep().unwrap();
    assert_eq!(source.faces.len(), 2);
    assert_eq!(
        source.shells.len(),
        1,
        "同一真实Edge连通区域应属于一个开放壳；共点才分壳"
    );
    assert_eq!(source.shells[0].id, shell);
    assert_eq!(source.shells[0].faces.len(), 2);
    let decoded = source.to_brep().unwrap();
    for face in &decoded.topology.faces {
        decoded
            .certify_surface_face_pull(face.id, source.tolerance)
            .unwrap();
    }
}

#[test]
fn unrelated_valid_closed_shell_root_survives_a_line_on_the_other_open_face() {
    let mut allocate = allocate("roots");
    let base = face(xy(), &mut allocate);
    let cap = face(
        DirectBodyPlane {
            origin: [8., 0., 5.],
            ..xy()
        },
        &mut allocate,
    );
    let solid = extrude_open_face(&cap, &cap.faces[0].id, 1., &mut allocate)
        .unwrap()
        .source;
    let mut closed = solid.to_brep().unwrap().topology;
    closed.solids.clear();
    let decoded = base.to_brep().unwrap();
    let mut topology = decoded.topology;
    let mut roots = decoded.roots;
    let map = append_brep(&mut topology, &closed);
    roots.push(E::Shell(map.shells[0]));
    let source =
        DirectBodySource::from_brep_with_roots(&topology, 1e-5, &roots, &mut allocate).unwrap();
    source.to_brep().unwrap();
    let untouched = source.shells[1].clone();
    let selected = source.faces[0].id.clone();
    let edit = changed(
        insert_planar_face_line(
            &source,
            &selected,
            [0.5, 0.5],
            [1.5, 0.5],
            DirectBodyLineBudget::default(),
            &mut allocate,
        )
        .unwrap(),
    );
    edit.source.to_brep().unwrap();
    assert_eq!(
        edit.source.shells.iter().find(|s| s.id == untouched.id),
        Some(&untouched)
    );
    assert!(
        edit.source
            .roots
            .as_ref()
            .unwrap()
            .contains(&DirectBodyElementRef {
                kind: DirectBodyElementKind::Shell,
                id: untouched.id,
            })
    );
}
