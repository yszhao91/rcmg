use super::*;
use alloc::vec;

fn square() -> IndexedPolygonMesh {
    IndexedPolygonMesh {
        vertices: vec![[0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.]],
        faces: vec![vec![0, 1, 2, 3]],
    }
}
fn run(mesh: &IndexedPolygonMesh) -> Result<CatmullClarkResult, CatmullClarkError> {
    subdivide_catmull_clark(
        mesh,
        CatmullClarkOptions { iterations: 1 },
        CatmullClarkLimits::default(),
    )
}
fn near(a: [f32; 3], b: [f32; 3]) {
    for axis in 0..3 {
        assert!((a[axis] - b[axis]).abs() < 1e-6, "{a:?} != {b:?}");
    }
}

#[test]
fn boundary_square_uses_cubic_boundary_weights_and_four_quads() {
    let input = square();
    let result = run(&input).unwrap();
    assert_eq!(result.report.output_vertices, 9);
    assert_eq!(result.report.output_faces, 4);
    near(result.mesh.vertices[0], [0.125, 0.125, 0.]);
    near(result.mesh.vertices[4], [0.5, 0.5, 0.]);
    assert!(result.mesh.faces.iter().all(|f| f.len() == 4));
    assert_eq!(input, square(), "不得修改作者的输入");
}

#[test]
fn asymmetric_shared_edge_has_one_point_and_uses_both_face_centers() {
    let mut input = square();
    input.vertices.extend([[3., 0., 2.], [3., 1., 2.]]);
    input.faces.push(vec![1, 4, 5, 2]);
    let output = run(&input).unwrap().mesh;
    assert_eq!(output.vertices.len(), 6 + 7 + 2);
    assert_eq!(output.faces.len(), 8);
    assert_eq!(
        output
            .vertices
            .iter()
            .filter(|p| **p == [1.125, 0.5, 0.25])
            .count(),
        1
    );
    assert!(topology::build(&output).is_ok());
}

#[test]
fn cube_extraordinary_valence_matches_independent_classic_weights() {
    let input = IndexedPolygonMesh {
        vertices: vec![
            [-1., -1., -1.],
            [1., -1., -1.],
            [1., 1., -1.],
            [-1., 1., -1.],
            [-1., -1., 1.],
            [1., -1., 1.],
            [1., 1., 1.],
            [-1., 1., 1.],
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
    let result = run(&input).unwrap();
    assert_eq!(
        (result.mesh.vertices.len(), result.mesh.faces.len()),
        (26, 24)
    );
    for (before, after) in input.vertices.iter().zip(&result.mesh.vertices) {
        near(*after, before.map(|v| v * 5.0 / 9.0));
    }
    let next = run(&result.mesh).unwrap();
    assert_eq!((next.mesh.vertices.len(), next.mesh.faces.len()), (98, 96));
}

#[test]
fn triangle_and_quad_mixed_input_is_supported() {
    let mut input = square();
    input.vertices.push([2., 0., 0.]);
    input.faces.push(vec![1, 4, 2]);
    let output = run(&input).unwrap().mesh;
    assert_eq!((output.vertices.len(), output.faces.len()), (13, 7));
    assert!(topology::build(&output).is_ok());
}

#[test]
fn invalid_faces_are_rejected_before_geometry_access() {
    for face in [
        vec![],
        vec![0, 1],
        vec![0, 1, 9],
        vec![0, 1, 1],
        vec![0, 2, 1, 3],
    ] {
        let mut input = square();
        input.faces = vec![face];
        assert!(matches!(
            run(&input),
            Err(CatmullClarkError::InvalidFace { face: 0 })
        ));
    }
    for duplicate in [vec![1, 2, 3, 0], vec![3, 2, 1, 0]] {
        let mut input = square();
        input.faces.push(duplicate);
        assert_eq!(
            run(&input).unwrap_err(),
            CatmullClarkError::InvalidFace { face: 1 }
        );
    }
}

#[test]
fn winding_three_face_edges_and_bow_tie_vertices_are_rejected() {
    let input = IndexedPolygonMesh {
        vertices: vec![
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [0., -1., 0.],
            [0., 0., 1.],
        ],
        faces: vec![vec![0, 1, 2], vec![0, 1, 3]],
    };
    assert!(matches!(
        run(&input),
        Err(CatmullClarkError::InvalidEdge { .. })
    ));
    let mut three = input.clone();
    three.faces = vec![vec![0, 1, 2], vec![1, 0, 3], vec![0, 1, 4]];
    assert!(matches!(
        run(&three),
        Err(CatmullClarkError::InvalidEdge { .. })
    ));
    let mut bow = input;
    bow.faces = vec![vec![0, 1, 2], vec![0, 3, 4]];
    assert_eq!(
        run(&bow).unwrap_err(),
        CatmullClarkError::NonManifoldVertex { vertex: 0 }
    );
}

#[test]
fn nonfinite_input_and_collinear_face_are_rejected() {
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut input = square();
        input.vertices[0][0] = value;
        assert_eq!(
            run(&input).unwrap_err(),
            CatmullClarkError::NonFiniteVertex { vertex: 0 }
        );
    }
    let input = IndexedPolygonMesh {
        vertices: vec![[0., 0., 0.], [1., 0., 0.], [2., 0., 0.]],
        faces: vec![vec![0, 1, 2]],
    };
    assert!(matches!(
        run(&input),
        Err(CatmullClarkError::InvalidFace { .. })
    ));
}

#[test]
fn every_resource_budget_is_enforced_and_second_level_is_predicted() {
    use CatmullClarkBudget::*;
    for (resource, limits) in [
        (
            InputVertices,
            CatmullClarkLimits {
                max_input_vertices: 3,
                ..Default::default()
            },
        ),
        (
            InputFaces,
            CatmullClarkLimits {
                max_input_faces: 1,
                ..Default::default()
            },
        ),
        (
            InputCorners,
            CatmullClarkLimits {
                max_input_corners: 3,
                ..Default::default()
            },
        ),
        (
            OutputVertices,
            CatmullClarkLimits {
                max_output_vertices: 8,
                ..Default::default()
            },
        ),
        (
            OutputFaces,
            CatmullClarkLimits {
                max_output_faces: 3,
                ..Default::default()
            },
        ),
        (
            OutputCorners,
            CatmullClarkLimits {
                max_output_corners: 15,
                ..Default::default()
            },
        ),
    ] {
        let mut input = square();
        if resource == InputFaces {
            input.faces.push(vec![3, 2, 1, 0]);
        }
        assert!(
            matches!(subdivide_catmull_clark(&input,CatmullClarkOptions { iterations:1 },limits),
            Err(CatmullClarkError::BudgetExceeded { resource:r,.. }) if r==resource)
        );
    }
    assert!(matches!(
        subdivide_catmull_clark(
            &square(),
            CatmullClarkOptions { iterations: 2 },
            CatmullClarkLimits {
                max_output_faces: 4,
                ..Default::default()
            }
        ),
        Err(CatmullClarkError::BudgetExceeded {
            resource: OutputFaces,
            requested: 16,
            maximum: 4
        })
    ));
    for iterations in [0, 4] {
        assert_eq!(
            subdivide_catmull_clark(
                &square(),
                CatmullClarkOptions { iterations },
                Default::default()
            )
            .unwrap_err(),
            CatmullClarkError::InvalidIterations
        );
    }
}

#[test]
fn empty_input_and_isolated_vertices_preserve_their_meaning() {
    let input = IndexedPolygonMesh {
        vertices: vec![[8., 9., 10.]],
        faces: vec![],
    };
    assert_eq!(run(&input).unwrap().mesh, input);
    let empty = IndexedPolygonMesh {
        vertices: vec![],
        faces: vec![],
    };
    assert_eq!(run(&empty).unwrap().mesh, empty);
}

#[path = "tests/geometry.rs"]
mod geometry;
#[path = "tests/halfedge.rs"]
mod halfedge;
