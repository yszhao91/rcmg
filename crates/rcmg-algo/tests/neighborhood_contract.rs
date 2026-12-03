//! 公共 Mesh 平滑的独立几何合同，以及优化前后的旧顺序对照。
use rcmg_algo::mesh_processing::Mesh;
use rcmg_core::XYZ;

fn legacy(mesh: &mut Mesh, iterations: usize, lambda: f32) {
    for _ in 0..iterations {
        let positions: Vec<_> = (0..mesh.vertices.len())
            .map(|i| {
                let mut neighbors = Vec::new();
                for triangle in &mesh.triangles {
                    if triangle.indices.contains(&i) {
                        for &j in &triangle.indices {
                            if j != i && !neighbors.contains(&j) {
                                neighbors.push(j);
                            }
                        }
                    }
                }
                let old = mesh.vertices[i].position;
                if neighbors.is_empty() {
                    return old;
                }
                let mut sum = XYZ::new(0., 0., 0.);
                for &j in &neighbors {
                    sum += mesh.vertices[j].position;
                }
                let n = neighbors.len() as f32;
                let avg = XYZ::new(sum.x / n, sum.y / n, sum.z / n);
                XYZ::new(
                    old.x + lambda * (avg.x - old.x),
                    old.y + lambda * (avg.y - old.y),
                    old.z + lambda * (avg.z - old.z),
                )
            })
            .collect();
        for (vertex, position) in mesh.vertices.iter_mut().zip(positions) {
            vertex.position = position;
        }
    }
    mesh.recalculate_normals();
}

fn assert_bits(a: &Mesh, b: &Mesh) {
    for (a, b) in a.vertices.iter().zip(&b.vertices) {
        for (a, b) in [(a.position, b.position), (a.normal, b.normal)] {
            assert_eq!(
                [a.x.to_bits(), a.y.to_bits(), a.z.to_bits()],
                [b.x.to_bits(), b.y.to_bits(), b.z.to_bits()]
            );
        }
    }
}

fn grid(side: usize) -> Mesh {
    let mut mesh = Mesh::new();
    for y in 0..side {
        for x in 0..side {
            mesh.add_vertex(
                XYZ::new(x as f32, y as f32, ((x * 3 + y * 7) % 11) as f32 * 0.01),
                XYZ::new(0., 0., 1.),
            );
        }
    }
    for y in 0..side - 1 {
        for x in 0..side - 1 {
            let a = y * side + x;
            mesh.add_triangle(a, a + 1, a + side);
            mesh.add_triangle(a + 1, a + side + 1, a + side);
        }
    }
    mesh
}

#[test]
fn tetrahedron_uniform_laplacian_matches_analytic_contraction() {
    let mut mesh = Mesh::new();
    for p in [[1., 1., 1.], [1., -1., -1.], [-1., 1., -1.], [-1., -1., 1.]] {
        mesh.add_vertex(XYZ::new(p[0], p[1], p[2]), XYZ::new(0., 0., 0.));
    }
    for [a, b, c] in [[0, 1, 2], [0, 3, 1], [0, 2, 3], [1, 3, 2]] {
        mesh.add_triangle(a, b, c);
    }
    let before = mesh.clone();
    mesh.laplacian_smooth(1, 0.5);
    for (a, b) in mesh.vertices.iter().zip(before.vertices) {
        assert!((a.position - b.position / 3.).length() < 1e-6);
    }
}

#[test]
fn ordered_neighbors_match_legacy_through_degeneracy_and_multiple_steps() {
    let mut fixture = grid(6);
    fixture.add_vertex(XYZ::new(1e8, 0., 0.), XYZ::new(3., 4., 5.));
    fixture.add_triangle(0, 0, 1);
    fixture.add_triangle(2, 1, 0);
    fixture.add_triangle(0, 1, 2);
    fixture.add_triangle(0, 1, 2);
    fixture.vertices[1].position.z = 1e8;
    fixture.vertices[6].position.z = -1e8;
    for count in [0, 1, 3] {
        for lambda in [-0.1, 0., 0.25, 1.] {
            let mut expected = fixture.clone();
            let mut actual = fixture.clone();
            legacy(&mut expected, count, lambda);
            actual.laplacian_smooth(count, lambda);
            assert_bits(&actual, &expected);
        }
    }
}

#[test]
#[ignore = "显式 CPU 对照测量，不作为 App 帧率证据"]
fn neighborhood_cpu_comparison() {
    use std::{hint::black_box, time::Instant};
    for side in [12, 24, 48] {
        let fixture = grid(side);
        let mut old_ms = Vec::new();
        let mut new_ms = Vec::new();
        for repetition in 0..6 {
            {
                let old_first = repetition % 2 == 0;
                let mut old = fixture.clone();
                let mut new = fixture.clone();
                for old_path in [old_first, !old_first] {
                    let start = Instant::now();
                    if old_path {
                        legacy(black_box(&mut old), 3, 0.25);
                        old_ms.push(start.elapsed().as_secs_f64() * 1000.);
                    } else {
                        black_box(&mut new).laplacian_smooth(3, 0.25);
                        new_ms.push(start.elapsed().as_secs_f64() * 1000.);
                    }
                }
                assert_bits(&old, &new);
            }
        }
        println!(
            "side={side} vertices={} triangles={} iterations=3 legacy_ms={old_ms:?} current_ms={new_ms:?}",
            fixture.vertices.len(),
            fixture.triangles.len()
        );
    }
}
