use super::*;
use crate::subdivision::LoopSubdivisionLimits;

#[test]
fn test_halfedge_mesh_creation() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2, 3]];

    let mesh = HalfEdgeMesh::new(vertices, faces);

    assert_eq!(mesh.vertices.len(), 4);
    assert_eq!(mesh.faces.len(), 1);
}

#[test]
fn test_catmull_clark_subdivide() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2, 3]];

    let mesh = HalfEdgeMesh::new(vertices, faces);
    let subdivided = mesh.catmull_clark_subdivide();

    // 细分后应该有更多顶点和面
    assert!(subdivided.vertices.len() > mesh.vertices.len());
    assert!(subdivided.faces.len() > mesh.faces.len());
}

#[test]
fn test_loop_subdivide() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2]];

    let mesh = HalfEdgeMesh::new(vertices, faces);
    let subdivided = mesh
        .loop_subdivide(LoopSubdivisionLimits::default())
        .unwrap();

    // Loop 细分：1 个三角形 -> 4 个三角形
    assert_eq!(subdivided.faces.len(), 4);
}

#[test]
fn test_halfedge_mesh_single_triangle() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2]];

    let mesh = HalfEdgeMesh::new(vertices, faces);

    assert_eq!(mesh.vertices.len(), 3);
    assert_eq!(mesh.faces.len(), 1);
}

#[test]
fn test_catmull_clark_subdivide_multiple_iterations() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2, 3]];

    let mesh = HalfEdgeMesh::new(vertices, faces);
    let subdivided1 = mesh.catmull_clark_subdivide();
    let subdivided2 = subdivided1.catmull_clark_subdivide();

    // 多次细分应该持续增加顶点数
    assert!(subdivided2.vertices.len() > subdivided1.vertices.len());
}

#[test]
fn test_loop_subdivide_multiple_triangles() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
        XYZ::new(1.5, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2], vec![1, 3, 2]];

    let mesh = HalfEdgeMesh::new(vertices, faces);
    let subdivided = mesh
        .loop_subdivide(LoopSubdivisionLimits::default())
        .unwrap();

    // 2 个三角形 -> 8 个三角形
    assert_eq!(subdivided.faces.len(), 8);
}

#[test]
fn test_halfedge_mesh_degenerate_face() {
    let vertices = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

    let faces = vec![vec![0, 1]]; // 退化面（只有 2 个顶点）

    let mesh = HalfEdgeMesh::new(vertices, faces);

    // 应该能处理退化情况
    assert_eq!(mesh.vertices.len(), 2);
}

#[test]
fn test_catmull_clark_preserves_planarity() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2, 3]];

    let mesh = HalfEdgeMesh::new(vertices, faces);
    let subdivided = mesh.catmull_clark_subdivide();

    // 平面网格细分后应该保持在同一平面
    for vertex in &subdivided.vertices {
        assert!((vertex.z - 0.0).abs() < 1e-5);
    }
}

#[test]
fn test_loop_subdivide_preserves_planarity() {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
    ];

    let faces = vec![vec![0, 1, 2]];

    let mesh = HalfEdgeMesh::new(vertices, faces);
    let subdivided = mesh
        .loop_subdivide(LoopSubdivisionLimits::default())
        .unwrap();

    // 平面三角形细分后应该保持在同一平面
    for vertex in &subdivided.vertices {
        assert!((vertex.z - 0.0).abs() < 1e-5);
    }
}
