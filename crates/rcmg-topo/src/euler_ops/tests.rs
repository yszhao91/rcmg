use crate::BRep;
use rcmg_core::XYZ;

#[test]
fn test_make_edge_vertex() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));

    let edit = brep
        .make_edge_vertex(v0, XYZ::new(1.0, 0.0, 0.0), 1000)
        .unwrap();

    assert_eq!(brep.vertices.len(), 2);
    assert_eq!(brep.edges.len(), 1);
    let v1 = edit.created_vertex.unwrap();
    let e0 = edit.created_edge.unwrap();
    assert_eq!(brep.edges[e0].start, v0);
    assert_eq!(brep.edges[e0].end, v1);
}

#[test]
fn test_make_edge_face() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);

    let edit = brep
        .make_edge_face(v2, v0, alloc::vec![e0, e1], 1000)
        .unwrap();
    let f0 = edit.created_face.unwrap();

    assert_eq!(brep.edges.len(), 3);
    assert_eq!(brep.faces.len(), 1);
    assert_eq!(brep.faces[f0].outer_loop.len(), 3);
}

#[test]
fn test_kill_edge_vertex() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    let e0 = brep.add_edge(v0, v1);

    brep.kill_edge_vertex(e0, 1000).unwrap();
    assert_eq!((brep.vertices.len(), brep.edges.len()), (1, 0));
}

#[test]
fn test_split_edge_make_vertex() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(2.0, 0.0, 0.0));

    let e0 = brep.add_edge(v0, v1);

    let result = brep.split_edge_make_vertex(e0, 1000).unwrap();
    let new_vertex = result.created_vertex.unwrap();

    assert_eq!(brep.vertices.len(), 3);
    assert_eq!(brep.edges.len(), 2);

    // 检查中点位置
    let mid_pos = brep.vertices[new_vertex].position;
    assert!((mid_pos.x - 1.0).abs() < 1e-6);
}

#[test]
fn test_join_edge_kill_vertex() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(2.0, 0.0, 0.0));

    brep.add_edge(v0, v1);
    brep.add_edge(v1, v2);

    brep.join_edge_kill_vertex(v1, 1000).unwrap();
    assert_eq!((brep.vertices.len(), brep.edges.len()), (2, 1));
}

#[test]
fn test_euler_characteristic_after_mev() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));

    // MEV: V=2, E=1, F=0 => χ = 2 - 1 + 0 = 1
    brep.make_edge_vertex(v0, XYZ::new(1.0, 0.0, 0.0), 1000)
        .unwrap();

    assert_eq!(brep.euler_characteristic(), 1);
}

#[test]
fn test_euler_characteristic_after_mef() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);

    // MEF: V=3, E=3, F=1 => χ = 3 - 3 + 1 = 1
    brep.make_edge_face(v2, v0, alloc::vec![e0, e1], 1000)
        .unwrap();

    assert_eq!(brep.euler_characteristic(), 1);
}
