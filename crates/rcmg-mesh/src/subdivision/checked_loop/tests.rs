use super::{
    LoopSubdivisionError, LoopSubdivisionLimits, LoopSubdivisionOptions, subdivide_loop_triangles,
};
use crate::simplification::IndexedTriangleMesh;

fn generous_limits() -> LoopSubdivisionLimits {
    LoopSubdivisionLimits {
        max_input_vertices: 32,
        max_input_triangles: 32,
        max_output_vertices: 256,
        max_output_triangles: 256,
        max_iterations: 3,
    }
}

fn square() -> IndexedTriangleMesh {
    IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

#[test]
fn shared_edges_create_one_stencil_and_boundary_vertices_follow_loop_rule() {
    let result = subdivide_loop_triangles(
        &square(),
        LoopSubdivisionOptions { iterations: 1 },
        generous_limits(),
    )
    .expect("带边界的双三角形应可细分");

    assert_eq!(
        result.mesh.vertices.len(),
        9,
        "共享对角线必须只创建一个边点"
    );
    assert_eq!(result.mesh.triangles.len(), 8);
    assert_eq!(result.mesh.vertices[0], [0.125, 0.125, 0.0]);
    assert_eq!(result.mesh.vertices[1], [0.875, 0.125, 0.0]);
    assert_eq!(result.mesh.vertices[5], [0.5, 0.5, 0.0]);
    assert_eq!(result.report.output_vertices, 9);
    assert_eq!(result.report.iterations, 1);
}

#[test]
fn interior_vertex_uses_loop_cosine_weight_from_a_closed_tetrahedron() {
    let tetrahedron = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        triangles: vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    };
    let result = subdivide_loop_triangles(
        &tetrahedron,
        LoopSubdivisionOptions { iterations: 1 },
        generous_limits(),
    )
    .expect("闭合四面体应可细分");

    assert_eq!(result.mesh.vertices[0], [3.0 / 16.0; 3]);
    assert_eq!(result.mesh.vertices.len(), 10);
    assert_eq!(result.mesh.triangles.len(), 16);
}

#[test]
fn rejects_bow_tie_vertex_even_when_no_edge_has_more_than_two_faces() {
    let bow_tie = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 3, 4]],
    };
    let error = subdivide_loop_triangles(
        &bow_tie,
        LoopSubdivisionOptions { iterations: 1 },
        generous_limits(),
    )
    .expect_err("共用顶点但扇形断开的网格不是流形");

    assert_eq!(error, LoopSubdivisionError::NonManifoldVertex { vertex: 0 });
}

#[test]
fn rejects_same_winding_on_a_shared_edge() {
    let mesh = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [0, 1, 3]],
    };
    let error = subdivide_loop_triangles(
        &mesh,
        LoopSubdivisionOptions { iterations: 1 },
        generous_limits(),
    )
    .expect_err("共享边两侧必须反向定向");

    assert_eq!(
        error,
        LoopSubdivisionError::InconsistentWinding {
            first: 0,
            second: 1
        }
    );
}

#[test]
fn rejects_three_faces_on_an_edge_and_checks_output_budget_before_building() {
    let non_manifold = IndexedTriangleMesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
        triangles: vec![[0, 1, 2], [1, 0, 3], [0, 1, 4]],
    };
    assert!(matches!(
        subdivide_loop_triangles(
            &non_manifold,
            LoopSubdivisionOptions { iterations: 1 },
            generous_limits(),
        ),
        Err(LoopSubdivisionError::NonManifoldEdge {
            first: 0,
            second: 1
        })
    ));

    let mut limits = generous_limits();
    limits.max_output_triangles = 7;
    assert_eq!(
        subdivide_loop_triangles(&square(), LoopSubdivisionOptions { iterations: 1 }, limits,)
            .expect_err("必须在分配细分面之前拒绝超预算输出"),
        LoopSubdivisionError::OutputTriangleBudget {
            requested: 8,
            maximum: 7
        }
    );
}

#[test]
fn rejects_invalid_coordinates_indices_degenerate_faces_and_excess_iterations() {
    let mut invalid = square();
    invalid.vertices[0][0] = f32::NAN;
    assert!(matches!(
        subdivide_loop_triangles(
            &invalid,
            LoopSubdivisionOptions { iterations: 1 },
            generous_limits(),
        ),
        Err(LoopSubdivisionError::NonFiniteVertex { vertex: 0 })
    ));

    let mut invalid = square();
    invalid.triangles[0][0] = 9;
    assert!(matches!(
        subdivide_loop_triangles(
            &invalid,
            LoopSubdivisionOptions { iterations: 1 },
            generous_limits(),
        ),
        Err(LoopSubdivisionError::IndexOutOfBounds {
            triangle: 0,
            vertex: 9
        })
    ));

    let mut invalid = square();
    invalid.triangles[0] = [0, 1, 1];
    assert!(matches!(
        subdivide_loop_triangles(
            &invalid,
            LoopSubdivisionOptions { iterations: 1 },
            generous_limits(),
        ),
        Err(LoopSubdivisionError::RepeatedTriangleVertex { triangle: 0 })
    ));

    assert_eq!(
        subdivide_loop_triangles(
            &square(),
            LoopSubdivisionOptions { iterations: 4 },
            generous_limits(),
        )
        .expect_err("迭代次数必须受限"),
        LoopSubdivisionError::InvalidIterations
    );
}
