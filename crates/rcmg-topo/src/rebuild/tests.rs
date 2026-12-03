use super::*;

#[test]
fn test_edge_creation() {
    let edge1 = Edge::new(0, 1);
    let edge2 = Edge::new(1, 0);

    // 边应该被规范化
    assert_eq!(edge1, edge2);
    assert_eq!(edge1.start, 0);
    assert_eq!(edge1.end, 1);
}

#[test]
fn test_edge_contains() {
    let edge = Edge::new(0, 1);

    assert!(edge.contains(0));
    assert!(edge.contains(1));
    assert!(!edge.contains(2));
}

#[test]
fn test_face_edges() {
    let face = Face::new(0, 1, 2);
    let edges = face.edges();

    assert_eq!(edges.len(), 3);
    assert_eq!(edges[0], Edge::new(0, 1));
    assert_eq!(edges[1], Edge::new(1, 2));
    assert_eq!(edges[2], Edge::new(2, 0));
}

#[test]
fn test_topology_mesh_from_triangles() {
    let triangles = vec![
        Triangle::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ),
        Triangle::new(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ),
    ];

    let mesh = TopologyMesh::from_triangles(&triangles, 1e-6);

    assert_eq!(mesh.vertices.len(), 4);
    assert_eq!(mesh.faces.len(), 2);
}

#[test]
fn test_topology_mesh_vertex_merging() {
    let triangles = vec![
        Triangle::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ),
        Triangle::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        ),
    ];

    let mesh = TopologyMesh::from_triangles(&triangles, 1e-6);

    // 共享顶点应该被合并
    assert_eq!(mesh.vertices.len(), 4);
    assert_eq!(mesh.faces.len(), 2);
}

#[test]
fn test_find_boundary_edges() {
    let triangles = vec![Triangle::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )];

    let mesh = TopologyMesh::from_triangles(&triangles, 1e-6);
    let boundary_edges = mesh.find_boundary_edges();

    // 单个三角形有 3 条边界边
    assert_eq!(boundary_edges.len(), 3);
}

#[test]
fn test_remove_duplicate_faces() {
    let mut mesh = TopologyMesh::new();
    mesh.vertices.push(XYZ::new(0.0, 0.0, 0.0));
    mesh.vertices.push(XYZ::new(1.0, 0.0, 0.0));
    mesh.vertices.push(XYZ::new(0.0, 1.0, 0.0));

    mesh.faces.push(Face::new(0, 1, 2));
    mesh.faces.push(Face::new(0, 1, 2));

    mesh.remove_duplicate_faces();

    assert_eq!(mesh.faces.len(), 1);
}

#[test]
fn test_topology_builder() {
    let triangles = vec![Triangle::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )];

    let builder = TopologyBuilder::default();
    let mesh = builder.rebuild(&triangles).unwrap();

    assert_eq!(mesh.vertices.len(), 3);
    assert_eq!(mesh.faces.len(), 1);
}

#[test]
fn test_topology_validation() {
    let triangles = vec![Triangle::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )];

    let builder = TopologyBuilder::default();
    let mesh = builder.rebuild(&triangles).unwrap();
    let validation = builder.validate(&mesh);

    assert!(!validation.is_closed);
    assert!(validation.is_manifold);
    assert_eq!(validation.boundary_edge_count, 3);
}
