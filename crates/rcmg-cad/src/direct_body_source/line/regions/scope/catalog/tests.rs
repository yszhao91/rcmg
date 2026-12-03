//! 目录完整性与编辑资格分开；只调用现有公开API，不用新Catalog自证求交结果。
use super::*;
use crate::direct_body_source::{
    DirectBodyLineBudget, DirectBodyLineEditResult, DirectBodyLineError, DirectBodyRootLineRequest,
    DirectBodySource, insert_planar_root_line,
};
use alloc::format;
use core::cell::Cell;
use rcmg_topo::{BRepTopology, CurveGeometry, ExactTopologyEntity as E};

fn xy() -> crate::direct_body_source::DirectBodyPlane {
    crate::direct_body_source::DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
fn source(lines: &[[[f32; 2]; 2]]) -> DirectBodySource {
    let mut t = BRepTopology::new();
    for p in lines {
        let [start, end] = p.map(|p| XYZ::new(p[0], p[1], 0.));
        let a = t.add_vertex(start);
        let b = t.add_vertex(end);
        t.add_edge(a, b, CurveGeometry::Line { start, end }, (0., 1.));
    }
    let roots = (0..t.edges.len())
        .map(|i| E::Edge(EdgeId(i)))
        .collect::<Vec<_>>();
    let mut n = 0;
    DirectBodySource::from_brep_with_roots(&t, 1e-5, &roots, &mut || {
        n += 1;
        format!("catalog_{n}")
    })
    .unwrap()
}
fn remote(n: usize) -> DirectBodySource {
    source(
        &(0..n)
            .map(|i| {
                let x = 100. + 4. * i as f32;
                [[x, -1.], [x, 1.]]
            })
            .collect::<Vec<_>>(),
    )
}
fn request() -> DirectBodyRootLineRequest<'static> {
    DirectBodyRootLineRequest {
        plane: xy(),
        start: [-2., 0.],
        end: [-1., 0.],
        endpoint_vertices: [None, None],
    }
}

#[test]
fn complete_thousand_edge_directory_does_not_consume_per_edit_budgets() {
    let s = remote(1000);
    let frozen = serde_json::to_vec(&s).unwrap();
    let facts = s
        .planar_root_line_scope(
            xy(),
            DirectBodyLineBudget {
                max_plane_edges: 0,
                max_arrangement_half_edges: 0,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(facts.faces.is_empty());
    assert_eq!((facts.edges.len(), facts.vertices.len()), (1000, 2000));
    for (e, row) in s.edges.iter().zip(&facts.edges) {
        assert_eq!(e.id, row.edge_id);
        assert_eq!(
            e.parameter_range.map(f32::to_bits),
            [
                row.parameter_range.0.to_bits(),
                row.parameter_range.1.to_bits()
            ]
        );
    }
    for (v, row) in s.vertices.iter().zip(&facts.vertices) {
        assert_eq!(v.id, row.vertex_id);
        assert_eq!(
            v.position.map(f32::to_bits),
            row.source_point.map(f32::to_bits)
        );
        assert_eq!(
            [v.position[0].to_bits(), v.position[1].to_bits()],
            row.source_uv.map(f32::to_bits)
        );
    }
    assert_eq!(serde_json::to_vec(&s).unwrap(), frozen);
}

#[test]
fn native_actual_source_root_and_face_directories_keep_all_original_bits() {
    let s: DirectBodySource = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/direct_root_line_actual25_area_before.json"
    )))
    .unwrap();
    let frozen = serde_json::to_vec(&s).unwrap();
    assert_eq!(
        (s.version, s.vertices.len(), s.edges.len(), s.faces.len()),
        (4, 25, 31, 8)
    );
    let root = s.planar_root_line_scope(xy(), Default::default()).unwrap();
    let face = s
        .planar_face_line_scope(&s.faces[0].id, Default::default())
        .unwrap();
    assert_eq!(
        (root.faces.len(), root.edges.len(), root.vertices.len()),
        (8, 31, 25)
    );
    assert_eq!(root.faces, face.faces);
    assert_eq!(root.edges, face.edges);
    assert_eq!(root.vertices, face.vertices);
    let plane = &s.plane_supports.as_ref().unwrap()[0];
    for row in &root.vertices {
        let uv = &s
            .planar_vertex_parameters
            .as_ref()
            .unwrap()
            .iter()
            .find(|v| v.vertex_id == row.vertex_id && v.plane_id == plane.id)
            .unwrap()
            .uv;
        assert_eq!(uv.map(f32::to_bits), row.source_uv.map(f32::to_bits));
        let v = s.vertices.iter().find(|v| v.id == row.vertex_id).unwrap();
        assert_eq!(
            v.position.map(f32::to_bits),
            row.source_point.map(f32::to_bits)
        );
    }
    assert_eq!(serde_json::to_vec(&s).unwrap(), frozen);
}

#[test]
fn a_truly_connected_closure_still_obeys_the_original_edit_capacity() {
    let mut t = BRepTopology::new();
    let mut previous = t.add_vertex(XYZ::new(0., 0., 0.));
    for i in 0..64 {
        let start = t.vertices[previous.0].point;
        let end = XYZ::new((i + 1) as f32, 0., 0.);
        let next = t.add_vertex(end);
        t.add_edge(previous, next, CurveGeometry::Line { start, end }, (0., 1.));
        previous = next;
    }
    let roots = (0..64).map(|i| E::Edge(EdgeId(i))).collect::<Vec<_>>();
    let mut n = 0;
    let s = DirectBodySource::from_brep_with_roots(&t, 1e-5, &roots, &mut || {
        n += 1;
        format!("connected_{n}")
    })
    .unwrap();
    let frozen = serde_json::to_vec(&s).unwrap();
    let budget = DirectBodyLineBudget::default();
    assert_eq!(budget.max_plane_edges, 64);
    let facts = s.planar_root_line_scope(xy(), budget).unwrap();
    assert_eq!((facts.edges.len(), facts.vertices.len()), (64, 65));
    let count = Cell::new(0);
    let result = insert_planar_root_line(
        &s,
        DirectBodyRootLineRequest {
            plane: xy(),
            start: [-1., 0.],
            end: [0., 0.],
            endpoint_vertices: [None, None],
        },
        budget,
        &mut || {
            count.set(count.get() + 1);
            format!("not-allowed-{}", count.get())
        },
    );
    assert!(matches!(result, Err(DirectBodyLineError::Budget)));
    assert_eq!(count.get(), 0);
    assert_eq!(serde_json::to_vec(&s).unwrap(), frozen);
}

#[test]
fn native_directory_is_not_an_atomic_old_network_certificate() {
    let s = source(&[[[0., 0.], [2., 0.]], [[1., 0.], [3., 0.]]]);
    let frozen = serde_json::to_vec(&s).unwrap();
    let facts = s.planar_root_line_scope(xy(), Default::default()).unwrap();
    assert_eq!((facts.edges.len(), facts.vertices.len()), (2, 4));
    let result = insert_planar_root_line(&s, request(), Default::default(), &mut || {
        panic!("旧旧Overlap拒绝不得申请ID")
    });
    assert!(matches!(
        result,
        Err(DirectBodyLineError::UnsupportedIntersection)
    ));
    assert_eq!(serde_json::to_vec(&s).unwrap(), frozen);
}

#[test]
fn full_source_budget_is_still_required_for_a_read_only_directory() {
    let s = remote(1);
    let frozen = serde_json::to_vec(&s).unwrap();
    let result = s.planar_root_line_scope(
        xy(),
        DirectBodyLineBudget {
            max_source_elements: 1,
            ..Default::default()
        },
    );
    assert!(matches!(result, Err(DirectBodyLineError::Budget)));
    assert_eq!(serde_json::to_vec(&s).unwrap(), frozen);
}

#[test]
fn a_small_valid_edit_still_uses_the_original_public_transaction() {
    let s = remote(1);
    let frozen = serde_json::to_vec(&s).unwrap();
    let mut n = 0;
    let DirectBodyLineEditResult::Changed(edit) =
        insert_planar_root_line(&s, request(), Default::default(), &mut || {
            n += 1;
            format!("small-edit-{n}")
        })
        .unwrap()
    else {
        panic!("有效小源新增仍应Changed")
    };
    assert_eq!(
        (
            edit.source.vertices.len(),
            edit.source.edges.len(),
            edit.source.faces.len()
        ),
        (4, 2, 0)
    );
    assert_eq!(edit.inserted_edges.len(), 1);
    for v in &s.vertices {
        assert_eq!(edit.source.vertices.iter().find(|n| n.id == v.id), Some(v));
    }
    for e in &s.edges {
        assert_eq!(edit.source.edges.iter().find(|n| n.id == e.id), Some(e));
    }
    edit.source.to_brep().unwrap();
    assert_eq!(serde_json::to_vec(&s).unwrap(), frozen);
}
