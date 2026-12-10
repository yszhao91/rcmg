//! 真正编辑的独立消费者与失败原子性；不以bool成功或自调用validator签收。
#[path = "euler_edit/support.rs"]
mod support;
use rcmg_core::XYZ;
use rcmg_topo::{BRep, BRepOperationError as Error, Compound, Shell, TopologyValidator};
use support::*;

#[test]
fn leaf_erasure_maps_live_compound_indices_and_ignores_stale_cache() {
    let mut m = BRep::new();
    for x in 0..4 {
        m.add_vertex(XYZ::new(x as f32, 0., 0.));
    }
    m.add_edge(0, 1);
    m.add_edge(0, 2);
    m.add_edge(2, 3);
    let mut compound = Compound::new();
    compound.vertices = vec![0, 1, 2, 3];
    compound.edges = vec![0, 1, 2];
    m.vertices[0].edges.clear();
    let chi = m.euler_characteristic();
    let r = m.kill_edge_vertex(0, 1000).unwrap();
    assert_eq!(r.map.vertices, vec![Some(0), None, Some(1), Some(2)]);
    assert_eq!(r.map.edges, vec![None, Some(0), Some(1)]);
    compound.vertices = compound
        .vertices
        .into_iter()
        .filter_map(|id| r.map.vertices[id])
        .collect();
    compound.edges = compound
        .edges
        .into_iter()
        .filter_map(|id| r.map.edges[id])
        .collect();
    assert_eq!(compound.vertices, vec![0, 1, 2]);
    assert_eq!(compound.edges, vec![0, 1]);
    assert_eq!((m.edges[0].start, m.edges[0].end), (0, 1));
    assert_eq!(m.vertices[1].position.x, 2.);
    assert_eq!(m.euler_characteristic(), chi);
    oracle(&m);
}
#[test]
fn split_and_join_restore_all_rings_and_real_geometry_with_reverse_shared_use() {
    let mut m = square();
    let before = snapshot(&m);
    let chi = m.euler_characteristic();
    let added = m.split_edge_make_vertex(2, 1000).unwrap();
    assert_eq!(m.faces[0].outer_loop, vec![0, 1, 2, 5]);
    assert_eq!(m.faces[1].outer_loop, vec![5, 2, 3, 4]);
    assert_eq!(m.vertices[4].position, XYZ::new(0.5, 0.5, 0.));
    oracle(&m);
    let result = m
        .join_edge_kill_vertex(added.created_vertex.unwrap(), 1000)
        .unwrap();
    assert_eq!(result.map.vertices[4], None);
    assert_eq!(result.map.edges[5], None);
    assert_eq!(snapshot(&m), before);
    assert_eq!(m.euler_characteristic(), chi);
    oracle(&m);
}
#[test]
fn real_shared_edge_face_join_remaps_shell_and_preserves_convex_area() {
    let mut m = square();
    let chi = m.euler_characteristic();
    let mut shell = Shell::new(vec![0, 1]);
    let before = shell.area(&m).unwrap();
    let result = m.kill_edge_face(2, 0, 1000).unwrap();
    shell.faces = shell
        .faces
        .into_iter()
        .filter_map(|id| result.map.faces[id])
        .collect();
    assert_eq!(shell.faces, vec![0]);
    assert_eq!(result.map.faces, vec![None, Some(0)]);
    assert_eq!(result.map.edges[2], None);
    assert_eq!(m.faces[0].outer_loop, vec![0, 1, 2, 3]);
    assert!((shell.area(&m).unwrap() - before).abs() < 1e-6);
    assert_eq!(m.euler_characteristic(), chi);
    oracle(&m);
}
#[test]
fn face_merge_keeps_hole_and_hole_euler_contribution() {
    let mut m = square();
    hole(&mut m);
    let chi = m.euler_characteristic();
    assert_eq!(chi, 0);
    let old = m.faces[0].inner_loops[0].clone();
    let report = m.kill_edge_face(2, 0, 1000).unwrap();
    assert_eq!(m.faces[0].inner_loops.len(), 1);
    assert_eq!(
        m.faces[0].inner_loops[0],
        old.iter()
            .map(|&e| report.map.edges[e].unwrap())
            .collect::<Vec<_>>()
    );
    assert_eq!(m.euler_characteristic(), chi);
    oracle(&m);
}
#[test]
fn boundary_face_deletion_retains_unselected_wires_and_degree_two_join_changes_bend() {
    let mut m = square();
    m.kill_edge_face(0, 0, 1000).unwrap();
    assert_eq!((m.edges.len(), m.faces.len()), (4, 1));
    oracle(&m);
    let mut m = BRep::new();
    for p in [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 1., 0.),
        XYZ::new(2., 0., 0.),
    ] {
        m.add_vertex(p);
    }
    m.add_edge(1, 0);
    m.add_edge(2, 1);
    let r = m.join_edge_kill_vertex(1, 1000).unwrap();
    assert_eq!(r.map.vertices[1], None);
    assert_eq!(m.edges.len(), 1);
    let e = &m.edges[0];
    assert_eq!(
        (m.vertices[e.start].position.y, m.vertices[e.end].position.y),
        (0., 0.)
    );
    oracle(&m);
}
#[test]
fn every_expected_failure_leaves_original_tables_and_caches_unchanged() {
    let mut m = square();
    let before = snapshot(&m);
    assert!(matches!(
        m.kill_edge_vertex(2, 1000),
        Err(Error::InvalidDegree { .. })
    ));
    assert_eq!(snapshot(&m), before);
    assert!(matches!(
        m.kill_edge_face(0, 1, 1000),
        Err(Error::NotOuterBoundary { .. })
    ));
    assert_eq!(snapshot(&m), before);
    assert_eq!(m.split_edge_make_vertex(2, 1), Err(Error::Budget));
    assert_eq!(snapshot(&m), before);
    assert_eq!(
        m.make_edge_vertex(100, XYZ::new(2., 2., 0.), 1000),
        Err(Error::VertexNotFound(100))
    );
    assert_eq!(snapshot(&m), before);
    assert!(matches!(
        m.join_edge_kill_vertex(1, 1000),
        Err(Error::InvalidLoop(_))
    ));
    assert_eq!(snapshot(&m), before);
    let mut wire = BRep::new();
    wire.add_vertex(XYZ::new(0., 0., 0.));
    wire.add_vertex(XYZ::new(1., 0., 0.));
    wire.add_edge(0, 1);
    let before = snapshot(&wire);
    assert_eq!(
        wire.make_edge_vertex(1, XYZ::new(2., 0., 0.), 3),
        Err(Error::Budget)
    );
    assert_eq!(snapshot(&wire), before);
}
#[test]
fn open_or_duplicate_loops_and_invalid_holes_are_rejected_by_shared_boundary_query() {
    let mut m = square();
    m.faces[0].outer_loop = vec![0, 1, 3];
    assert!(!m.validate());
    assert!(TopologyValidator::new(&m).check_face_loops(0).is_err());
    let before = snapshot(&m);
    assert_eq!(m.kill_edge_face(0, 0, 1000), Err(Error::InvalidLoop(0)));
    assert_eq!(snapshot(&m), before);
    let mut m = square();
    m.faces[0].inner_loops.push(vec![usize::MAX, 0, 1]);
    assert!(!m.validate());
    assert_eq!(m.boundary_vertices(&[0, 0, 0]), Err(Error::InvalidBoundary));
}
#[test]
fn rounded_split_and_nonfinite_new_point_are_explicit_not_empty_success() {
    let mut m = BRep::new();
    m.add_vertex(XYZ::new(0., 0., 0.));
    m.add_vertex(XYZ::new(f32::from_bits(1), 0., 0.));
    m.add_edge(0, 1);
    let before = snapshot(&m);
    assert_eq!(
        m.split_edge_make_vertex(0, 1000),
        Err(Error::UnrepresentableSplit(0))
    );
    assert_eq!(snapshot(&m), before);
    assert_eq!(
        m.make_edge_vertex(0, XYZ::new(f32::NAN, 0., 0.), 1000),
        Err(Error::NonFinitePosition(2))
    );
    assert_eq!(snapshot(&m), before);
}

#[test]
fn externally_poisoned_cache_is_not_cloned_as_authoritative_budgeted_data() {
    let mut m = BRep::new();
    m.add_vertex(XYZ::new(0., 0., 0.));
    m.add_vertex(XYZ::new(1., 0., 0.));
    m.add_edge(0, 1);
    m.vertices[0].edges = vec![usize::MAX; 100_000];
    m.kill_edge_vertex(0, 10).unwrap();
    assert_eq!(m.vertices.len(), 1);
    assert!(m.vertices[0].edges.is_empty());
    oracle(&m);
}

#[test]
fn growth_admission_counts_new_ring_records_and_each_shared_edge_use() {
    let mut m = BRep::new();
    for p in [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(1., 1., 0.),
    ] {
        m.add_vertex(p);
    }
    m.add_edge(0, 1);
    m.add_edge(1, 2);
    let before = snapshot(&m);
    assert_eq!(m.make_edge_face(2, 0, vec![0, 1], 10), Err(Error::Budget));
    assert_eq!(snapshot(&m), before);
    m.make_edge_face(2, 0, vec![0, 1], 11).unwrap();
    oracle(&m);
    let mut m = square();
    let before = snapshot(&m);
    // 来源:4V+5E+2F+2环+6use=19；拆共享边再加1V/1E/2use=23。
    assert_eq!(m.split_edge_make_vertex(2, 22), Err(Error::Budget));
    assert_eq!(snapshot(&m), before);
    m.split_edge_make_vertex(2, 23).unwrap();
    oracle(&m);
}

#[test]
fn boundary_face_erase_keeps_hole_wires_and_reports_the_real_euler_change() {
    let mut m = square();
    hole(&mut m);
    let before = m.euler_characteristic();
    let hole_edges = m.faces[0].inner_loops[0].clone();
    let edit = m.kill_edge_face(0, 0, 1000).unwrap();
    assert_eq!(m.euler_characteristic(), before + 1);
    for old in hole_edges {
        let e = &m.edges[edit.map.edges[old].unwrap()];
        assert_eq!((e.left_face, e.right_face), (None, None));
    }
    oracle(&m);
}
