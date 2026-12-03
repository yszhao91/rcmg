//! 既有事实与新增预算分别收费；合法曲面闭壳根不被Line发布误降政策。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, ExactTopologyEntity as E};

#[test]
fn existing_sixty_four_remote_edges_preserve_all_old_rows_when_a_local_edge_is_inserted() {
    let mut allocate = allocator();
    let mut topology = BRepTopology::new();
    for x in 0..64 {
        let start = XYZ::new(x as f32, -1., 0.);
        let end = XYZ::new(x as f32, 1., 0.);
        let a = topology.add_vertex(start);
        let b = topology.add_vertex(end);
        topology.add_edge(a, b, CurveGeometry::Line { start, end }, (0., 1.));
    }
    let source = DirectBodySource::from_brep_with_roots(
        &topology,
        1e-5,
        &(0..64)
            .map(|at| E::Edge(rcmg_topo::EdgeId(at)))
            .collect::<Vec<_>>(),
        &mut allocate,
    )
    .unwrap();
    let before = source.clone();
    let budget = DirectBodyLineBudget::default();
    let facts = source.planar_root_line_scope(xy(), budget).unwrap();
    assert_eq!((facts.edges.len(), facts.vertices.len()), (64, 128));
    let frozen = serde_json::to_vec(&source).unwrap();
    let calls = Cell::new(0usize);
    let edit = changed(
        insert_planar_root_line(
            &source,
            DirectBodyRootLineRequest {
                plane: xy(),
                start: [-2., 0.],
                end: [-1., 0.],
                endpoint_vertices: [None, None],
            },
            budget,
            &mut || {
                calls.set(calls.get() + 1);
                format!("local-new-{}", calls.get())
            },
        )
        .unwrap(),
    );
    assert!(calls.get() > 0, "真实Changed必须经原allocator发布新身份");
    let next = &edit.source;
    assert_eq!(
        (next.vertices.len(), next.edges.len(), next.faces.len()),
        (130, 65, 0)
    );
    assert_eq!(next.roots.as_ref().unwrap().len(), 65);
    assert_eq!(edit.inserted_edges.len(), 1);
    assert_eq!(budget.max_plane_edges, 64, "未提高默认K预算");
    for old in &source.vertices {
        let row = next.vertices.iter().find(|row| row.id == old.id).unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(old).unwrap()
        );
        assert_eq!(
            row.position.map(f32::to_bits),
            old.position.map(f32::to_bits)
        );
    }
    for old in &source.edges {
        let row = next.edges.iter().find(|row| row.id == old.id).unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(old).unwrap()
        );
        assert_eq!(
            row.parameter_range.map(f32::to_bits),
            old.parameter_range.map(f32::to_bits)
        );
    }
    for root in source.roots.as_ref().unwrap() {
        assert!(next.roots.as_ref().unwrap().contains(root));
    }
    // 原fixture的已有native声明若存在必须逐行保持；不为测试改写原64线来源。
    for old in source.plane_supports.iter().flatten() {
        let row = next
            .plane_supports
            .as_ref()
            .unwrap()
            .iter()
            .find(|row| row.id == old.id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(old).unwrap()
        );
    }
    for old in source.planar_vertex_parameters.iter().flatten() {
        let row = next
            .planar_vertex_parameters
            .as_ref()
            .unwrap()
            .iter()
            .find(|row| row.plane_id == old.plane_id && row.vertex_id == old.vertex_id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(old).unwrap()
        );
    }
    for old in source.planar_edge_parameters.iter().flatten() {
        let row = next
            .planar_edge_parameters
            .as_ref()
            .unwrap()
            .iter()
            .find(|row| row.plane_id == old.plane_id && row.edge_id == old.edge_id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(old).unwrap()
        );
    }
    let edge = next
        .edges
        .iter()
        .find(|edge| edge.id == edit.inserted_edges[0])
        .unwrap();
    assert!(!source.edges.iter().any(|old| old.id == edge.id));
    assert_eq!(
        [edge.start_vertex.clone(), edge.end_vertex.clone()],
        edit.endpoint_vertices
    );
    assert_eq!(
        edge.parameter_range.map(f32::to_bits),
        [0., 1.].map(f32::to_bits)
    );
    let expected = [[-2., 0., 0.], [-1., 0., 0.]];
    let line = edge.line().unwrap();
    assert_eq!(
        [line.start, line.end].map(|p| p.map(f32::to_bits)),
        expected.map(|p| p.map(f32::to_bits))
    );
    for (id, point) in edit.endpoint_vertices.iter().zip(expected) {
        assert!(!source.vertices.iter().any(|old| &old.id == id));
        let row = next.vertices.iter().find(|row| &row.id == id).unwrap();
        assert_eq!(row.position.map(f32::to_bits), point.map(f32::to_bits));
    }
    assert_eq!(
        next.vertices
            .iter()
            .filter(|row| !source.vertices.iter().any(|old| old.id == row.id))
            .count(),
        2
    );
    assert!(
        next.roots
            .as_ref()
            .unwrap()
            .contains(&DirectBodyElementRef {
                kind: DirectBodyElementKind::Edge,
                id: edge.id.clone(),
            })
    );
    next.to_brep().unwrap();
    let bytes = serde_json::to_vec(next).unwrap();
    let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&read, next);
    assert_eq!(serde_json::to_vec(&read).unwrap(), bytes);
    read.to_brep().unwrap();
    let facts = read.planar_root_line_scope(xy(), budget).unwrap();
    assert_eq!((facts.edges.len(), facts.vertices.len()), (65, 130));
    assert_eq!(source, before);
    assert_eq!(serde_json::to_vec(&source).unwrap(), frozen);
}

#[test]
fn a_line_preserves_the_unrelated_explicit_closed_shell_root_and_its_native_tables() {
    let mut allocate = allocator();
    let make_face = |plane, a: &mut dyn FnMut() -> String| {
        create_planar_face(
            PlanarFaceRequest {
                plane,
                outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
                holes: &[],
                tolerance: 1e-5,
            },
            &mut || a(),
        )
        .unwrap()
    };
    let open = make_face(xy(), &mut allocate);
    let cap = make_face(
        DirectBodyPlane {
            origin: [8., 0., 5.],
            ..xy()
        },
        &mut allocate,
    );
    let closed = extrude_open_face(&cap, &cap.faces[0].id, 1., &mut allocate)
        .unwrap()
        .source;
    let mut other = closed.to_brep().unwrap().topology;
    other.solids.clear();
    let decoded = open.to_brep().unwrap();
    let mut topology = decoded.topology;
    let mut roots = decoded.roots;
    let appended = crate::api::kernel::topology::append_brep(&mut topology, &other);
    roots.push(E::Shell(appended.shells[0]));
    let source =
        DirectBodySource::from_brep_with_roots(&topology, 1e-5, &roots, &mut allocate).unwrap();
    let original = source.clone();
    let shell = source.shells.iter().find(|s| s.closed).unwrap().clone();
    let edited = changed(
        insert_planar_face_line(
            &source,
            &source.faces[0].id,
            [0.5, 0.5],
            [1.5, 0.5],
            DirectBodyLineBudget::default(),
            &mut allocate,
        )
        .unwrap(),
    )
    .source;
    edited.to_brep().unwrap();
    assert_eq!(
        edited.shells.iter().find(|s| s.id == shell.id),
        Some(&shell)
    );
    for face_id in &shell.faces {
        let face = original.faces.iter().find(|f| &f.id == face_id).unwrap();
        assert_eq!(edited.faces.iter().find(|f| f.id == face.id), Some(face));
    }
    assert!(
        edited
            .roots
            .as_ref()
            .unwrap()
            .contains(&DirectBodyElementRef {
                kind: DirectBodyElementKind::Shell,
                id: shell.id,
            })
    );
    assert_eq!(source, original);
}
