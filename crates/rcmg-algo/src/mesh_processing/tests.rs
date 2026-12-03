use super::*;

#[test]
fn test_mesh_creation() {
    let mut mesh = Mesh::new();
    assert_eq!(mesh.vertices.len(), 0);
    assert_eq!(mesh.triangles.len(), 0);

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));

    assert_eq!(mesh.vertices.len(), 3);
    assert_eq!(v0, 0);
    assert_eq!(v1, 1);
    assert_eq!(v2, 2);

    let t0 = mesh.add_triangle(v0, v1, v2);
    assert!(t0.is_some());
    assert_eq!(t0.unwrap(), 0);
    assert_eq!(mesh.triangles.len(), 1);
}

#[test]
fn test_mesh_bounding_box() {
    let mut mesh = Mesh::new();
    mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    mesh.add_vertex(XYZ::new(2.0, 3.0, 1.0), XYZ::new(0.0, 0.0, 1.0));

    let bbox = mesh.bounding_box().unwrap();
    assert_eq!(bbox.min, XYZ::new(0.0, 0.0, 0.0));
    assert_eq!(bbox.max, XYZ::new(2.0, 3.0, 1.0));
}

#[test]
fn test_triangle_normal() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    mesh.add_triangle(v0, v1, v2);

    let normal = mesh.triangle_normal(0).unwrap();
    assert!((normal.x - 0.0).abs() < 1e-5);
    assert!((normal.y - 0.0).abs() < 1e-5);
    assert!((normal.z - 1.0).abs() < 1e-5);
}

#[test]
fn test_recalculate_normals() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 0.0));
    mesh.add_triangle(v0, v1, v2);

    mesh.recalculate_normals();

    for vertex in &mesh.vertices {
        assert!((vertex.normal.x - 0.0).abs() < 1e-5);
        assert!((vertex.normal.y - 0.0).abs() < 1e-5);
        assert!((vertex.normal.z - 1.0).abs() < 1e-5);
    }
}

#[test]
fn test_laplacian_smooth() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.5), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    mesh.add_triangle(v0, v1, v2);

    let old_pos = mesh.vertices[1].position;
    mesh.laplacian_smooth(1, 0.5);
    let new_pos = mesh.vertices[1].position;

    // 平滑后，中间顶点应该向相邻顶点的平均位置移动
    assert!(new_pos.z < old_pos.z);
}

#[test]
fn test_remove_degenerate_triangles() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v3 = mesh.add_vertex(XYZ::new(0.5, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));

    mesh.add_triangle(v0, v1, v2); // 正常三角形
    mesh.add_triangle(v0, v1, v3); // 退化三角形（共线）

    let removed = mesh.remove_degenerate_triangles(0.01);
    assert_eq!(removed, 1);
    assert_eq!(mesh.triangles.len(), 1);
}

#[test]
fn test_remove_isolated_vertices() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let _v3 = mesh.add_vertex(XYZ::new(5.0, 5.0, 5.0), XYZ::new(0.0, 0.0, 1.0)); // 孤立顶点

    mesh.add_triangle(v0, v1, v2);

    let removed = mesh.remove_isolated_vertices();
    assert_eq!(removed, 1);
    assert_eq!(mesh.vertices.len(), 3);
}

#[test]
fn test_mesh_empty_bounding_box() {
    let mesh = Mesh::new();
    let bbox = mesh.bounding_box();
    assert!(bbox.is_none());
}

#[test]
fn test_add_triangle_invalid_indices() {
    let mut mesh = Mesh::new();
    let result = mesh.add_triangle(0, 1, 2);
    assert!(result.is_none());
}

#[test]
fn test_triangle_normal_invalid_index() {
    let mesh = Mesh::new();
    let normal = mesh.triangle_normal(0);
    assert!(normal.is_none());
}

#[test]
fn test_laplacian_smooth_zero_iterations() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.5), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    mesh.add_triangle(v0, v1, v2);

    let old_pos = mesh.vertices[1].position;
    mesh.laplacian_smooth(0, 0.5);
    let new_pos = mesh.vertices[1].position;

    assert_eq!(old_pos, new_pos);
}

#[test]
fn test_laplacian_smooth_zero_lambda() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.5), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    mesh.add_triangle(v0, v1, v2);

    let old_pos = mesh.vertices[1].position;
    mesh.laplacian_smooth(1, 0.0);
    let new_pos = mesh.vertices[1].position;

    assert_eq!(old_pos, new_pos);
}

#[test]
fn test_remove_degenerate_triangles_none() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    mesh.add_triangle(v0, v1, v2);

    let removed = mesh.remove_degenerate_triangles(0.01);
    assert_eq!(removed, 0);
    assert_eq!(mesh.triangles.len(), 1);
}

#[test]
fn test_remove_isolated_vertices_none() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let v2 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    mesh.add_triangle(v0, v1, v2);

    let removed = mesh.remove_isolated_vertices();
    assert_eq!(removed, 0);
    assert_eq!(mesh.vertices.len(), 3);
}

#[test]
fn test_recalculate_normals_empty_mesh() {
    let mut mesh = Mesh::new();
    mesh.recalculate_normals();
    assert_eq!(mesh.vertices.len(), 0);
}

#[test]
fn test_mesh_single_vertex_bounding_box() {
    let mut mesh = Mesh::new();
    mesh.add_vertex(XYZ::new(1.0, 2.0, 3.0), XYZ::new(0.0, 0.0, 1.0));

    let bbox = mesh.bounding_box().unwrap();
    assert_eq!(bbox.min, XYZ::new(1.0, 2.0, 3.0));
    assert_eq!(bbox.max, XYZ::new(1.0, 2.0, 3.0));
}
