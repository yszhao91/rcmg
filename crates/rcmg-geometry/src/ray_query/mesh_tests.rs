use super::*;
use rcmg_core::XYZ;

fn stacked_mesh() -> (Vec<XYZ<f64>>, Vec<[u32; 3]>) {
    (
        vec![
            XYZ::new(-1.0, -1.0, 5.0),
            XYZ::new(1.0, -1.0, 5.0),
            XYZ::new(0.0, 1.0, 5.0),
            XYZ::new(-1.0, -1.0, 2.0),
            XYZ::new(1.0, -1.0, 2.0),
            XYZ::new(0.0, 1.0, 2.0),
            XYZ::new(-1.0, -1.0, -2.0),
            XYZ::new(1.0, -1.0, -2.0),
            XYZ::new(0.0, 1.0, -2.0),
        ],
        vec![[0, 1, 2], [3, 4, 5], [6, 7, 8]],
    )
}

#[test]
fn mesh_hits_are_sorted_by_distance_and_keep_original_triangle_indices() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let (vertices, triangles) = stacked_mesh();
    let hits = ray_triangle_mesh(
        &ray,
        &vertices,
        &triangles,
        TriangleMeshRayQueryLimits::default(),
    )
    .unwrap();

    assert_eq!(
        hits.iter()
            .map(|hit| hit.triangle_index)
            .collect::<Vec<_>>(),
        [1, 0]
    );
    assert_eq!(
        hits.iter().map(|hit| hit.hit.distance).collect::<Vec<_>>(),
        [2.0, 5.0]
    );
    assert_eq!(hits[0].hit.point, XYZ::new(0.0, 0.0, 2.0));
    assert_eq!(hits[0].hit.barycentric, Some([0.25, 0.25, 0.5]));
}

#[test]
fn mesh_query_validates_all_indices_and_applies_the_nearest_hit_limit() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let (vertices, triangles) = stacked_mesh();
    let limited = ray_triangle_mesh(
        &ray,
        &vertices,
        &triangles,
        TriangleMeshRayQueryLimits {
            max_hits: 1,
            ..TriangleMeshRayQueryLimits::default()
        },
    )
    .unwrap();
    assert_eq!(limited.len(), 1);
    assert_eq!(limited[0].triangle_index, 1);

    let invalid = [[0, 1, 99]];
    assert_eq!(
        ray_triangle_mesh(
            &ray,
            &vertices,
            &invalid,
            TriangleMeshRayQueryLimits::default()
        ),
        Err(TriangleMeshRayQueryError::InvalidIndex {
            triangle_index: 0,
            corner: 2,
            vertex_index: 99,
            vertex_count: 9,
        })
    );
}

#[test]
fn mesh_query_checks_vertex_and_triangle_budgets_before_work() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let vertices = [XYZ::ZERO];
    let triangles = [[0, 0, 0]];
    assert_eq!(
        ray_triangle_mesh(
            &ray,
            &vertices,
            &triangles,
            TriangleMeshRayQueryLimits {
                max_vertices: 0,
                ..TriangleMeshRayQueryLimits::default()
            }
        ),
        Err(TriangleMeshRayQueryError::VertexBudget {
            requested: 1,
            maximum: 0,
        })
    );
    assert_eq!(
        ray_triangle_mesh(
            &ray,
            &vertices,
            &triangles,
            TriangleMeshRayQueryLimits {
                max_triangles: 0,
                ..TriangleMeshRayQueryLimits::default()
            }
        ),
        Err(TriangleMeshRayQueryError::TriangleBudget {
            requested: 1,
            maximum: 0,
        })
    );
}

#[test]
fn mesh_query_keeps_input_order_for_equal_distance_hits_and_rejects_bad_coordinates() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let vertices = [
        XYZ::new(-1.0, -1.0, 3.0),
        XYZ::new(1.0, -1.0, 3.0),
        XYZ::new(0.0, 1.0, 3.0),
    ];
    let duplicates = [[0, 1, 2], [0, 1, 2]];
    let tied = ray_triangle_mesh(
        &ray,
        &vertices,
        &duplicates,
        TriangleMeshRayQueryLimits::default(),
    )
    .unwrap();
    assert_eq!(
        tied.iter()
            .map(|hit| hit.triangle_index)
            .collect::<Vec<_>>(),
        [0, 1]
    );

    let invalid = [vertices[0], vertices[1], XYZ::new(0.0, 1.0, f64::NAN)];
    assert_eq!(
        ray_triangle_mesh(
            &ray,
            &invalid,
            &[[0, 1, 2]],
            TriangleMeshRayQueryLimits::default()
        ),
        Err(TriangleMeshRayQueryError::InvalidTriangle {
            triangle_index: 0,
            source: RayError::NonFiniteInput,
        })
    );
}
