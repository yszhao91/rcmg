//! 原半边回归，机械迁出。
use super::*;

#[test]
fn test_create_mesh() {
    let mesh = HalfedgeMesh::new();
    assert_eq!(mesh.vertices.len(), 0);
    assert_eq!(mesh.halfedges.len(), 0);
    assert_eq!(mesh.faces.len(), 0);
}

#[test]
fn test_add_vertex() {
    let mut mesh = HalfedgeMesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    assert_eq!(v0, 0);
    assert_eq!(v1, 1);
    assert_eq!(mesh.vertices.len(), 2);
}

#[test]
fn test_add_triangle() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let face = mesh.add_face(&[v0, v1, v2]);
    assert!(face.is_some());
    assert_eq!(mesh.faces.len(), 1);
    assert_eq!(mesh.halfedges.len(), 3);
}

#[test]
fn test_face_vertices() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let face = mesh.add_face(&[v0, v1, v2]).unwrap();
    let vertices = mesh.face_vertices(face);

    assert_eq!(vertices.len(), 3);
    assert_eq!(vertices[0], v0);
    assert_eq!(vertices[1], v1);
    assert_eq!(vertices[2], v2);
}

#[test]
fn test_add_quad() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0));

    let face = mesh.add_face(&[v0, v1, v2, v3]);
    assert!(face.is_some());
    assert_eq!(mesh.halfedges.len(), 4);
}

#[test]
fn test_mesh_stats() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let stats = mesh.stats();
    assert_eq!(stats.num_vertices, 3);
    assert_eq!(stats.num_halfedges, 3);
    assert_eq!(stats.num_faces, 1);
}

#[test]
fn test_invalid_face() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    // 少于 3 个顶点，应该失败
    let face = mesh.add_face(&[v0, v1]);
    assert!(face.is_none());
}

#[test]
fn test_multiple_faces() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(1.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);
    mesh.add_face(&[v1, v3, v2]);

    assert_eq!(mesh.faces.len(), 2);
    assert_eq!(mesh.halfedges.len(), 6);
}

#[test]
fn test_vertex_halfedges() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let halfedges = mesh.vertex_halfedges(v0);
    assert!(!halfedges.is_empty());
}

#[test]
fn test_vertex_vertices() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let neighbors = mesh.vertex_vertices(v0);
    assert!(neighbors.contains(&v1) || neighbors.contains(&v2));
}

#[test]
fn test_face_halfedges() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let face = mesh.add_face(&[v0, v1, v2]).unwrap();
    let halfedges = mesh.face_halfedges(face);

    assert_eq!(halfedges.len(), 3);
}

#[test]
fn test_boundary_detection() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    let face = mesh.add_face(&[v0, v1, v2]).unwrap();

    // 单个三角形的所有边都是边界
    assert!(mesh.is_boundary_face(face));
    assert!(mesh.is_boundary_vertex(v0));
}

#[test]
fn test_twin_connection() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(0.5, -1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);
    mesh.add_face(&[v1, v0, v3]); // 共享边 v0-v1

    // 检查共享边的 twin 是否正确连接
    let face0_halfedges = mesh.face_halfedges(0);
    let has_twin = face0_halfedges
        .iter()
        .any(|&he_idx| mesh.halfedges[he_idx].twin.is_some());

    assert!(has_twin, "共享边应该有 twin 连接");
}
