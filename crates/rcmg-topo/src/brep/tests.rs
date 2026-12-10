use super::*;

#[test]
fn test_brep_creation() {
    let brep = BRep::new();
    assert_eq!(brep.vertices.len(), 0);
    assert_eq!(brep.edges.len(), 0);
    assert_eq!(brep.faces.len(), 0);
}

#[test]
fn test_add_vertex() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    assert_eq!(v0, 0);
    assert_eq!(v1, 1);
    assert_eq!(brep.vertices.len(), 2);
}

#[test]
fn test_add_edge() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    let e0 = brep.add_edge(v0, v1);

    assert_eq!(e0, 0);
    assert_eq!(brep.edges.len(), 1);
    assert_eq!(brep.edges[0].start, v0);
    assert_eq!(brep.edges[0].end, v1);
}

#[test]
fn test_add_face() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let f0 = brep.add_face(vec![e0, e1, e2]);

    assert_eq!(f0, 0);
    assert_eq!(brep.faces.len(), 1);
}

#[test]
fn test_euler_characteristic() {
    let mut brep = BRep::new();

    // 创建三角形：V=3, E=3, F=1
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    brep.add_face(vec![e0, e1, e2]);

    // χ = V - E + F = 3 - 3 + 1 = 1
    assert_eq!(brep.euler_characteristic(), 1);
}

#[test]
fn test_boundary_edges() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    let e0 = brep.add_edge(v0, v1);

    let boundary = brep.boundary_edges();
    assert_eq!(boundary.len(), 1);
    assert_eq!(boundary[0], e0);
}

#[test]
fn test_vertex_degree() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    brep.add_edge(v0, v1);
    brep.add_edge(v0, v2);

    assert_eq!(brep.vertex_degree(v0), 2);
    assert_eq!(brep.vertex_degree(v1), 1);
}

#[test]
fn test_face_vertices() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v0);

    let f0 = brep.add_face(vec![e0, e1, e2]);

    let vertices = brep.face_vertices(f0);
    assert_eq!(vertices.len(), 3);
    assert_eq!(vertices[0], v0);
    assert_eq!(vertices[1], v1);
    assert_eq!(vertices[2], v2);
}

#[test]
fn test_validate() {
    let mut brep = BRep::new();
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    brep.add_edge(v0, v1);

    assert!(brep.validate());
}

#[test]
fn test_face_with_hole() {
    let mut brep = BRep::new();

    // 外环
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(2.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(2.0, 2.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(0.0, 2.0, 0.0));

    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v3);
    let e3 = brep.add_edge(v3, v0);

    let f0 = brep.add_face(vec![e0, e1, e2, e3]);

    // 内环（孔）
    let v4 = brep.add_vertex(XYZ::new(0.5, 0.5, 0.0));
    let v5 = brep.add_vertex(XYZ::new(1.5, 0.5, 0.0));
    let v6 = brep.add_vertex(XYZ::new(1.5, 1.5, 0.0));
    let v7 = brep.add_vertex(XYZ::new(0.5, 1.5, 0.0));

    let e4 = brep.add_edge(v4, v5);
    let e5 = brep.add_edge(v5, v6);
    let e6 = brep.add_edge(v6, v7);
    let e7 = brep.add_edge(v7, v4);

    brep.faces[f0].add_hole(vec![e4, e5, e6, e7]);

    assert_eq!(brep.faces[f0].inner_loops.len(), 1);
}
