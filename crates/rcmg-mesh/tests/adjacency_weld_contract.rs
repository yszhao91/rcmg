//! 原七域反例及真实半边细分/显示消费者；以面环集合与解析距离作为独立预期。
use rcmg_core::XYZ;
use rcmg_mesh::{
    HalfedgeMesh, IndexedTriangleMesh, LoopSubdivisionLimits, MeshPresentationOptions,
    MeshSimplificationOptions, build_mesh_presentation, build_source_mesh_presentation,
    loop_subdivide, simplify_indexed_triangle_mesh,
};
use std::collections::BTreeSet;

fn square() -> HalfedgeMesh {
    let mut mesh = HalfedgeMesh::new();
    for point in [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
        mesh.add_vertex(XYZ::new(point[0], point[1], 0.0));
    }
    mesh.add_face(&[0, 1, 2]).unwrap();
    mesh.add_face(&[0, 2, 3]).unwrap();
    mesh
}

#[test]
fn boundary_vertex_reports_its_entire_adjacent_face_fan() {
    let mesh = square();
    let mut faces = mesh.vertex_faces(0);
    faces.sort_unstable();
    assert_eq!(faces, vec![0, 1]);
    let mut neighbors = mesh.vertex_vertices(0);
    neighbors.sort_unstable();
    assert_eq!(neighbors, vec![1, 2, 3]);
    assert_eq!(mesh.vertex_degree(0), 3);
}

fn assert_face_ring_oracle(mesh: &HalfedgeMesh) {
    for vertex in 0..mesh.vertices.len() {
        let mut expected_faces = BTreeSet::new();
        let mut expected_neighbors = BTreeSet::new();
        for face in 0..mesh.faces.len() {
            let ring = mesh.face_vertices(face);
            if let Some(corner) = ring.iter().position(|v| *v == vertex) {
                expected_faces.insert(face);
                expected_neighbors.insert(ring[(corner + 1) % ring.len()]);
                expected_neighbors.insert(ring[(corner + ring.len() - 1) % ring.len()]);
            }
        }
        let faces = mesh.vertex_faces(vertex);
        let neighbors = mesh.vertex_vertices(vertex);
        assert_eq!(faces.len(), expected_faces.len());
        assert_eq!(neighbors.len(), expected_neighbors.len());
        assert_eq!(faces.into_iter().collect::<BTreeSet<_>>(), expected_faces);
        assert_eq!(
            neighbors.into_iter().collect::<BTreeSet<_>>(),
            expected_neighbors
        );
        assert_eq!(mesh.vertex_degree(vertex), expected_neighbors.len());
    }
}

#[test]
fn boundary_fan_is_complete_from_either_seed_and_an_isolated_vertex_is_empty() {
    let mut mesh = square();
    mesh.add_vertex(XYZ::new(5.0, 5.0, 0.0));
    assert_face_ring_oracle(&mesh);
    for index in 0..mesh.halfedges.len() {
        let vertex = mesh.halfedges[index].vertex;
        mesh.vertices[vertex].halfedge = Some(index);
        assert_face_ring_oracle(&mesh);
    }
}

#[test]
fn closed_fan_is_visited_once_and_loop_output_keeps_full_adjacency() {
    let mut mesh = HalfedgeMesh::new();
    for point in [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    ] {
        mesh.add_vertex(XYZ::new(point[0], point[1], point[2]));
    }
    for face in [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]] {
        mesh.add_face(&face).unwrap();
    }
    assert_face_ring_oracle(&mesh);
    for vertex in 0..4 {
        assert!(!mesh.is_boundary_vertex(vertex));
        assert_eq!(mesh.vertex_halfedges(vertex).len(), 3);
    }
    let subdivided = loop_subdivide(&square(), LoopSubdivisionLimits::default()).unwrap();
    assert_eq!(subdivided.vertices.len(), 9);
    assert_eq!(subdivided.faces.len(), 8);
    assert_face_ring_oracle(&subdivided);
}

fn cracked(first: [f32; 3], second: [f32; 3]) -> IndexedTriangleMesh {
    IndexedTriangleMesh {
        vertices: vec![
            first,
            [10.0, 0.0, 0.0],
            [10.0, 10.0, 0.0],
            second,
            [10.0, 10.0, 0.0],
            [0.0, 10.0, 0.0],
        ],
        triangles: vec![[0, 1, 2], [3, 4, 5]],
    }
}

fn check_weld(mesh: &IndexedTriangleMesh, expected_vertices: usize) {
    let result = simplify_indexed_triangle_mesh(
        mesh,
        MeshSimplificationOptions {
            target_triangle_count: 2,
            weld_tolerance: 1.0,
            maximum_collapses: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result.report.collapse_count, 0);
    assert_eq!(result.mesh.vertices.len(), expected_vertices);
    assert_eq!(result.mesh.triangles.len(), 2);
    assert_eq!(result.mesh.vertices[0], mesh.vertices[0]);
}

#[test]
fn metric_welding_finds_close_points_across_bucket_boundary() {
    check_weld(&cracked([0.49, 0.0, 0.0], [0.51, 0.0, 0.0]), 4);
    check_weld(&cracked([0.99, 0.0, 0.0], [1.01, 0.0, 0.0]), 4);
    check_weld(&cracked([-1.01, 0.0, 0.0], [-0.99, 0.0, 0.0]), 4);
    check_weld(&cracked([-0.5, 0.0, 0.0], [0.5, 0.0, 0.0]), 4);
}

#[test]
fn neighboring_buckets_still_require_euclidean_distance_acceptance() {
    check_weld(&cracked([0.99, 0.99, 0.0], [1.8, 1.8, 0.0]), 5);
    check_weld(&cracked([0.0, 0.0, 0.0], [1.001, 0.0, 0.0]), 5);
}

#[test]
fn metric_and_exact_presentation_keep_distinct_weld_and_source_contracts() {
    let mesh = cracked([0.49, 0.0, 0.0], [0.51, 0.0, 0.0]);
    let options = MeshPresentationOptions {
        weld_tolerance: 1.0,
        ..Default::default()
    };
    let metric = build_mesh_presentation(&mesh, options).unwrap();
    let exact = build_source_mesh_presentation(&mesh, options).unwrap();
    assert_eq!(metric.feature_edges.len(), 4);
    assert_eq!(exact.feature_edges.len(), 6);
    for result in [metric, exact] {
        assert_eq!(result.vertices, mesh.vertices);
        assert_eq!(result.triangle_sources, vec![0, 1]);
        assert_eq!(result.oriented_triangles.len(), 2);
    }
}
