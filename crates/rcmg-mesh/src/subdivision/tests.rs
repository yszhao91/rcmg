use super::*;
use crate::halfedge::HalfedgeMesh;
use rcmg_core::XYZ;

#[test]
fn test_loop_subdivide_triangle() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let subdivided = loop_subdivide(&mesh, LoopSubdivisionLimits::default()).unwrap();

    // 原始 3 个顶点 + 3 条边的中点 = 6 个顶点
    assert_eq!(subdivided.vertices.len(), 6);

    // 1 个三角形细分为 4 个三角形
    assert_eq!(subdivided.faces.len(), 4);
}

#[test]
fn test_loop_subdivide_two_triangles() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(1.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);
    mesh.add_face(&[v1, v3, v2]);

    let subdivided = loop_subdivide(&mesh, LoopSubdivisionLimits::default()).unwrap();

    // 原始 4 个顶点 + 5 条唯一边的细分点 = 9 个顶点
    assert_eq!(subdivided.vertices.len(), 9);

    // 2 个三角形细分为 8 个三角形
    assert_eq!(subdivided.faces.len(), 8);
    let twin_count = subdivided
        .halfedges
        .iter()
        .enumerate()
        .filter_map(|(index, halfedge)| halfedge.twin.map(|twin| (index, twin)))
        .count();
    assert!(twin_count > 0, "共享边必须在半边结果中保留双向对偶");
    for (index, halfedge) in subdivided.halfedges.iter().enumerate() {
        if let Some(twin) = halfedge.twin {
            assert_eq!(subdivided.halfedges[twin].twin, Some(index));
            let next = halfedge.next.unwrap();
            let twin_next = subdivided.halfedges[twin].next.unwrap();
            assert_eq!(
                halfedge.vertex, subdivided.halfedges[twin_next].vertex,
                "twin边必须反向"
            );
            assert_eq!(
                subdivided.halfedges[next].vertex,
                subdivided.halfedges[twin].vertex
            );
        }
    }
}

#[test]
fn loop_halfedge_adapter_rejects_corrupt_rings_and_non_triangular_faces() {
    let mut corrupt = HalfedgeMesh::new();
    let a = corrupt.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let b = corrupt.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let c = corrupt.add_vertex(XYZ::new(0.0, 1.0, 0.0));
    corrupt.add_face(&[a, b, c]);
    corrupt.halfedges[0].next = Some(usize::MAX);
    assert_eq!(
        loop_subdivide(&corrupt, LoopSubdivisionLimits::default()).unwrap_err(),
        LoopSubdivisionError::InvalidHalfedgeTopology
    );

    let mut polygon = HalfedgeMesh::new();
    let vertices = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ]
    .map(|point| polygon.add_vertex(point));
    polygon.add_face(&vertices);
    assert_eq!(
        loop_subdivide(&polygon, LoopSubdivisionLimits::default()).unwrap_err(),
        LoopSubdivisionError::NonTriangleFace {
            face: 0,
            vertex_count: 4,
        }
    );
}

#[test]
fn test_catmull_clark_subdivide_quad() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2, v3]);

    let subdivided = catmull_clark_subdivide(&mesh);

    // 1 个面点 + 4 个边点 + 4 个原始顶点 = 9 个顶点
    assert_eq!(subdivided.vertices.len(), 9);

    // 1 个四边形细分为 4 个四边形
    assert_eq!(subdivided.faces.len(), 4);
}

#[test]
fn test_catmull_clark_face_point_position() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(2.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(2.0, 2.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(0.0, 2.0, 0.0));

    mesh.add_face(&[v0, v1, v2, v3]);

    let subdivided = catmull_clark_subdivide(&mesh);

    // 面点应该在 (1.0, 1.0, 0.0)
    let face_point = subdivided.vertices[0].position;
    assert!((face_point.x - 1.0).abs() < 1e-6);
    assert!((face_point.y - 1.0).abs() < 1e-6);
    assert!((face_point.z - 0.0).abs() < 1e-6);
}

#[test]
fn test_loop_subdivide_preserves_planarity() {
    let mut mesh = HalfedgeMesh::new();

    // 平面三角形（z = 0）
    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let subdivided = loop_subdivide(&mesh, LoopSubdivisionLimits::default()).unwrap();

    // 所有顶点应该保持在 z = 0 平面上
    for vertex in &subdivided.vertices {
        assert!((vertex.position.z - 0.0).abs() < 1e-6);
    }
}

#[test]
fn test_catmull_clark_subdivide_triangle() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let subdivided = catmull_clark_subdivide(&mesh);

    // 1 个面点 + 3 个边点 + 3 个原始顶点 = 7 个顶点
    assert_eq!(subdivided.vertices.len(), 7);

    // 1 个三角形细分为 3 个四边形
    assert_eq!(subdivided.faces.len(), 3);
}

#[test]
fn test_loop_subdivide_empty_mesh() {
    let mesh = HalfedgeMesh::new();
    let subdivided = loop_subdivide(&mesh, LoopSubdivisionLimits::default()).unwrap();

    // 空网格细分后仍然为空
    assert_eq!(subdivided.vertices.len(), 0);
    assert_eq!(subdivided.faces.len(), 0);
}

#[test]
fn test_catmull_clark_subdivide_empty_mesh() {
    let mesh = HalfedgeMesh::new();
    let subdivided = catmull_clark_subdivide(&mesh);

    // 空网格细分后仍然为空
    assert_eq!(subdivided.vertices.len(), 0);
    assert_eq!(subdivided.faces.len(), 0);
}

#[test]
fn test_loop_subdivide_multiple_iterations() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let subdivided1 = loop_subdivide(&mesh, LoopSubdivisionLimits::default()).unwrap();
    let subdivided2 = loop_subdivide(&subdivided1, LoopSubdivisionLimits::default()).unwrap();

    // 多次细分应该持续增加顶点数
    assert!(subdivided2.vertices.len() > subdivided1.vertices.len());
    assert!(subdivided2.faces.len() > subdivided1.faces.len());
}

#[test]
fn test_catmull_clark_subdivide_multiple_iterations() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2, v3]);

    let subdivided1 = catmull_clark_subdivide(&mesh);
    let subdivided2 = catmull_clark_subdivide(&subdivided1);

    // 多次细分应该持续增加顶点数
    assert!(subdivided2.vertices.len() > subdivided1.vertices.len());
    assert!(subdivided2.faces.len() > subdivided1.faces.len());
}

#[test]
fn test_catmull_clark_preserves_planarity() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = mesh.add_vertex(XYZ::new(0.0, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2, v3]);

    let subdivided = catmull_clark_subdivide(&mesh);

    // 平面网格细分后应该保持在同一平面
    for vertex in &subdivided.vertices {
        assert!((vertex.position.z - 0.0).abs() < 1e-6);
    }
}

#[test]
fn test_loop_subdivide_boundary_vertices() {
    let mut mesh = HalfedgeMesh::new();

    let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));

    mesh.add_face(&[v0, v1, v2]);

    let subdivided = loop_subdivide(&mesh, LoopSubdivisionLimits::default()).unwrap();

    // 所有顶点应该有有效坐标
    for vertex in &subdivided.vertices {
        assert!(vertex.position.x.is_finite());
        assert!(vertex.position.y.is_finite());
        assert!(vertex.position.z.is_finite());
    }
}
