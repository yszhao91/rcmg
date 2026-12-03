//! 与原线性Oracle逐位比较身份/顺序，并以距离比较次数检验规模增长，不断言墙钟。
use super::*;
use rcmg_core::XYZ;

fn point(x: f32, y: f32, z: f32) -> XYZ<f32> {
    XYZ::new(x, y, z)
}
fn check(triangles: &[Triangle], tolerance: f32) {
    let old = linear(triangles, tolerance);
    let new = TopologyMesh::from_triangles(triangles, tolerance);
    let bits = |m: &TopologyMesh| {
        m.vertices
            .iter()
            .map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(&old), bits(&new));
    assert_eq!(old.faces, new.faces);
}

#[test]
fn strict_boundary_adjacent_cells_negative_zero_and_nontransitive_order_match_legacy() {
    let triangles = [
        Triangle::new(point(0., 0., 0.), point(1.5, 0., 0.), point(0.9, 0., 0.)),
        Triangle::new(point(1.99, 0., 0.), point(2.01, 0., 0.), point(8., 1., 0.)),
        Triangle::new(point(-0.01, 3., 0.), point(0.01, 3., 0.), point(0., 8., 0.)),
        Triangle::new(point(-0., 0., 0.), point(1., 0., 0.), point(2., 0., 0.)),
    ];
    for tolerance in [
        1.,
        -1.,
        0.01,
        0.,
        f32::MIN_POSITIVE,
        f32::INFINITY,
        f32::NAN,
    ] {
        check(&triangles, tolerance);
    }
    let mut index = VertexIndex::default();
    let mut mesh = TopologyMesh::new();
    for (x, expected) in [(0., 0), (1.5, 1), (0.9, 0)] {
        let p = point(x, 0., 0.);
        assert_eq!(
            index.insert(&mut mesh, p, cell(p, 2.).unwrap(), 1.),
            expected
        );
    }
}

#[test]
fn seeded_triangle_soups_and_extreme_fallback_keep_exact_vertex_and_face_identity() {
    let mut seed = 19_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) % 81) as f32 / 8. - 5.
    };
    let mut triangles = Vec::new();
    for _ in 0..800 {
        triangles.push(Triangle::new(
            point(next(), next(), next()),
            point(next(), next(), next()),
            point(next(), next(), next()),
        ));
    }
    for tolerance in [0.0001, 0.125, 0.2, 1., -0.125] {
        check(&triangles, tolerance);
    }
    let mut extreme = triangles[..2].to_vec();
    extreme[0].vertices[0].x = f32::MAX;
    check(&extreme, 0.0001);
    extreme[0].vertices[0].x = f32::NAN;
    check(&extreme, 1.);
}

#[test]
fn separated_cloud_and_duplicates_use_neighborhood_not_all_previous_vertices() {
    let mut mesh = TopologyMesh::new();
    let mut index = VertexIndex::default();
    for _ in 0..2 {
        for n in 0..5000 {
            let p = point(n as f32 * 10., 0., 0.);
            assert_eq!(index.insert(&mut mesh, p, cell(p, 2.).unwrap(), 1.), n);
        }
    }
    assert_eq!(mesh.vertices.len(), 5000);
    assert!(
        index.comparisons <= 10000,
        "距离比较不能退化为逐点全表扫描：{}",
        index.comparisons
    );
}
