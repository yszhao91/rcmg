//! 原壳位移测试意图归集；几何oracle来自平面/立方体及原凹面绕序，不以非空签收。
use rcmg_mesh::{
    IndexedPolygonMesh, MeshDisplacementBudget as Budget, MeshDisplacementError as Error,
    MeshDisplacementLimits as Limits, displace_vertices_by_face_normals as move_vertices,
    polygon_unit_normal,
};
fn plane() -> IndexedPolygonMesh<f64> {
    IndexedPolygonMesh {
        vertices: vec![[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
        faces: vec![vec![0, 1, 2, 3]],
    }
}
#[test]
fn test_offset_solid() {
    let mesh = IndexedPolygonMesh {
        vertices: vec![[0_f32, 0., 0.], [1., 0., 0.], [0.5, 1., 0.]],
        faces: vec![vec![0, 1, 2]],
    };
    let original = mesh.clone();
    let moved = move_vertices(&mesh, 0.1, Limits::default(), |_| true).unwrap();
    assert_eq!(moved.len(), 3);
    for (p, q) in moved.iter().zip(&mesh.vertices) {
        assert_eq!(p[0], q[0]);
        assert_eq!(p[1], q[1]);
        assert_eq!(p[2], 0.1);
    }
    assert_eq!(mesh, original);
}
#[test]
fn test_offset_solid_empty_faces() {
    let mesh = IndexedPolygonMesh {
        vertices: vec![[0_f64, 0., 0.], [1., 0., 0.]],
        faces: vec![],
    };
    assert_eq!(
        move_vertices(&mesh, 0.1, Limits::default(), |_| true).unwrap(),
        mesh.vertices
    );
}
#[test]
fn test_offset_solid_degenerate_face() {
    let mesh = IndexedPolygonMesh {
        vertices: vec![[0_f64, 0., 0.], [1., 0., 0.]],
        faces: vec![vec![0, 1]],
    };
    assert_eq!(
        move_vertices(&mesh, 0.1, Limits::default(), |_| true),
        Err(Error::InvalidFace { face: 0 })
    );
}
#[test]
fn concave_face_uses_its_full_winding_not_the_first_triangle() {
    let mesh = IndexedPolygonMesh {
        vertices: vec![
            [2_f64, 1., 0.],
            [1., 1., 0.],
            [1., 2., 0.],
            [0., 2., 0.],
            [0., 0., 0.],
            [2., 0., 0.],
        ],
        faces: vec![vec![0, 1, 2, 3, 4, 5]],
    };
    let original = mesh.clone();
    let moved = move_vertices(&mesh, 0.1, Limits::default(), |_| true).unwrap();
    assert!(
        moved.iter().all(|p| (p[2] - 0.1).abs() < 1e-12),
        "{moved:?}"
    );
    assert_eq!(mesh, original);
}
#[test]
fn cube_is_vertex_displacement_and_does_not_claim_support_plane_offset() {
    let mesh = IndexedPolygonMesh {
        vertices: vec![
            [0_f64, 0., 0.],
            [1., 0., 0.],
            [1., 1., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [1., 0., 1.],
            [1., 1., 1.],
            [0., 1., 1.],
        ],
        faces: vec![
            vec![0, 3, 2, 1],
            vec![4, 5, 6, 7],
            vec![0, 1, 5, 4],
            vec![1, 2, 6, 5],
            vec![2, 3, 7, 6],
            vec![3, 0, 4, 7],
        ],
    };
    let moved = move_vertices(&mesh, 0.1, Limits::default(), |_| true).unwrap();
    let a = 0.1 / 3_f64.sqrt();
    for (&source, target) in mesh.vertices.iter().zip(moved) {
        for axis in 0..3 {
            let expected = source[axis] + if source[axis] == 0. { -a } else { a };
            assert!((target[axis] - expected).abs() < 1e-14);
        }
    }
}
#[test]
fn native_f64_small_large_and_translated_faces_keep_the_same_plane_direction() {
    for scale in [1e-100_f64, 1., 1e100] {
        let mut mesh = plane();
        for p in &mut mesh.vertices {
            for value in p {
                *value *= scale;
            }
        }
        let moved = move_vertices(&mesh, 0.1 * scale, Limits::default(), |_| true).unwrap();
        for (p, q) in moved.iter().zip(&mesh.vertices) {
            assert_eq!(p[0], q[0]);
            assert_eq!(p[1], q[1]);
            assert_eq!(p[2], 0.1 * scale);
        }
    }
    let points = [
        [1e12, 1e12, 0.],
        [1e12 + 2., 1e12, 0.],
        [1e12 + 2., 1e12 + 1., 0.],
        [1e12, 1e12 + 1., 0.],
    ];
    assert_eq!(polygon_unit_normal(&points).unwrap(), [0., 0., 1.]);
    let reversed: Vec<_> = points.into_iter().rev().collect();
    assert_eq!(polygon_unit_normal(&reversed).unwrap(), [0., 0., -1.]);
}
#[test]
fn input_indices_duplicate_corners_and_nonfinite_vertices_are_rejected() {
    let mut mesh = plane();
    mesh.faces[0][2] = 99;
    assert_eq!(
        move_vertices(&mesh, 0.1, Limits::default(), |_| true),
        Err(Error::InvalidIndex {
            face: 0,
            corner: 2,
            vertex: 99
        })
    );
    mesh = plane();
    mesh.faces[0][2] = 1;
    assert_eq!(
        move_vertices(&mesh, 0.1, Limits::default(), |_| true),
        Err(Error::InvalidFace { face: 0 })
    );
    mesh = plane();
    mesh.vertices[2][0] = f64::NAN;
    assert_eq!(
        move_vertices(&mesh, 0.1, Limits::default(), |_| true),
        Err(Error::InvalidVertex { vertex: 2 })
    );
    assert_eq!(
        move_vertices(&plane(), f64::INFINITY, Limits::default(), |_| true),
        Err(Error::InvalidDistance)
    );
}
#[test]
fn each_budget_is_independent_and_cancellation_does_not_publish_partial_positions() {
    let mesh = plane();
    let limits = Limits {
        max_vertices: 3,
        ..Limits::default()
    };
    assert!(matches!(
        move_vertices(&mesh, 0.1, limits, |_| true),
        Err(Error::BudgetExceeded {
            resource: Budget::Vertices,
            ..
        })
    ));
    let limits = Limits {
        max_faces: 0,
        ..Limits::default()
    };
    assert!(matches!(
        move_vertices(&mesh, 0.1, limits, |_| true),
        Err(Error::BudgetExceeded {
            resource: Budget::Faces,
            ..
        })
    ));
    let limits = Limits {
        max_corners: 3,
        ..Limits::default()
    };
    assert!(matches!(
        move_vertices(&mesh, 0.1, limits, |_| true),
        Err(Error::BudgetExceeded {
            resource: Budget::Corners,
            ..
        })
    ));
    let limits = Limits {
        max_face_corners: 3,
        ..Limits::default()
    };
    assert!(matches!(
        move_vertices(&mesh, 0.1, limits, |_| true),
        Err(Error::BudgetExceeded {
            resource: Budget::FaceCorners,
            ..
        })
    ));
    let original = mesh.clone();
    assert_eq!(
        move_vertices(&mesh, 0.1, Limits::default(), |n| n < 3),
        Err(Error::Cancelled)
    );
    assert_eq!(mesh, original);
}
#[test]
fn opposite_normals_are_not_a_successful_zero_displacement() {
    let mut mesh = plane();
    mesh.faces.push(vec![3, 2, 1, 0]);
    assert_eq!(
        move_vertices(&mesh, 0.1, Limits::default(), |_| true),
        Err(Error::AmbiguousVertexNormal { vertex: 0 })
    );
}
#[test]
fn zero_distance_keeps_exact_bits_without_requiring_undefined_face_normals() {
    let mesh = IndexedPolygonMesh {
        vertices: vec![[-0_f64, 0., 0.], [1., 0., 0.], [2., 0., 0.]],
        faces: vec![vec![0, 1, 2]],
    };
    let out = move_vertices(&mesh, 0., Limits::default(), |_| true).unwrap();
    for (a, b) in out.iter().zip(&mesh.vertices) {
        for i in 0..3 {
            assert_eq!(a[i].to_bits(), b[i].to_bits());
        }
    }
}
