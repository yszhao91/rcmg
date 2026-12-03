//! 原六项默认显示测试，断言不变。
use super::*;
use alloc::vec;

#[test]
fn coplanar_diagonal_is_not_a_feature_edge() {
    let mesh = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    let output = build_mesh_presentation(&mesh, MeshPresentationOptions::default()).unwrap();
    assert_eq!(output.feature_edges.len(), 4);
    assert!(!output.feature_edges.contains(&[0, 2]));
    assert!(
        output
            .corner_normals
            .iter()
            .flatten()
            .all(|normal| *normal == [0.0, 0.0, 1.0])
    );
}

#[test]
fn right_angle_shared_edge_is_preserved() {
    let mesh = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        triangles: vec![[0, 1, 2], [0, 3, 1]],
    };
    let output = build_mesh_presentation(&mesh, MeshPresentationOptions::default()).unwrap();
    assert!(output.feature_edges.contains(&[0, 1]));
    assert_eq!(output.feature_edges.len(), 5);
    assert_ne!(output.corner_normals[0][0], output.corner_normals[1][0]);
}

#[test]
fn inconsistent_coplanar_winding_is_repaired_before_normal_analysis() {
    let mesh = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 3, 2]],
    };
    let output = build_mesh_presentation(&mesh, MeshPresentationOptions::default()).unwrap();
    assert_eq!(output.oriented_triangles[1], [0, 2, 3]);
    assert_eq!(output.feature_edges.len(), 4);
    assert!(
        output
            .corner_normals
            .iter()
            .flatten()
            .all(|normal| *normal == [0.0, 0.0, 1.0])
    );
}

#[test]
fn authoritative_brep_winding_is_preserved() {
    let mesh = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 3, 2]],
    };
    let output = build_mesh_presentation(
        &mesh,
        MeshPresentationOptions {
            repair_winding: false,
            ..MeshPresentationOptions::default()
        },
    )
    .unwrap();
    assert_eq!(output.oriented_triangles, mesh.triangles);
    assert_eq!(output.corner_normals[0][0], [0.0, 0.0, 1.0]);
    assert_eq!(output.corner_normals[1][0], [0.0, 0.0, -1.0]);
}

#[test]
fn duplicate_position_indices_are_welded_before_edge_classification() {
    let mesh = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [3, 4, 5]],
    };
    let output = build_mesh_presentation(&mesh, MeshPresentationOptions::default()).unwrap();
    assert_eq!(output.vertices.len(), 6);
    assert_eq!(output.feature_edges.len(), 4);
    assert_eq!(output.oriented_triangles, vec![[0, 1, 2], [3, 4, 5]]);
}

#[test]
fn source_mapping_survives_welded_degenerate_triangle_removal() {
    let mesh = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0e-8, 1.0e-8, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 3, 1]],
    };
    let output = build_mesh_presentation(&mesh, MeshPresentationOptions::default()).unwrap();
    assert_eq!(output.oriented_triangles, vec![[0, 1, 2]]);
    assert_eq!(output.triangle_sources, vec![0]);
}
