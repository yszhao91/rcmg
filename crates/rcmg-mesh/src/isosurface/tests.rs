use super::*;
use crate::IndexedTriangleMesh;
use alloc::{collections::BTreeMap, vec::Vec};

fn sample(n: [usize; 3], f: impl Fn(usize, usize, usize) -> f32) -> Vec<f32> {
    let mut values = Vec::new();
    for z in 0..n[2] {
        for y in 0..n[1] {
            for x in 0..n[0] {
                values.push(f(x, y, z));
            }
        }
    }
    values
}
fn extract(n: [usize; 3], values: &[f32], o: IsosurfaceOptions) -> IndexedTriangleMesh {
    marching_cubes(
        ScalarGrid {
            dimensions: n,
            values,
        },
        o,
    )
    .unwrap()
}

#[test]
fn all_256_classic_cases_use_actual_crossing_edges() {
    // 正常存储与经典角编号不同，独立列出每个角的载荷槽。
    let slots = [0, 1, 3, 2, 4, 5, 7, 6];
    for mask in 0..256 {
        let mut values = [1.0; 8];
        for (corner, slot) in slots.iter().enumerate() {
            if mask & (1 << corner) != 0 {
                values[*slot] = -1.0;
            }
        }
        let mesh = extract([2; 3], &values, Default::default());
        assert_eq!(
            mesh.triangles.is_empty(),
            mask == 0 || mask == 255,
            "case {mask}"
        );
        for p in mesh.vertices {
            assert_eq!(p.iter().filter(|v| **v == 0.5).count(), 1);
            let axis = p.iter().position(|v| *v == 0.5).unwrap();
            let mut a = p.map(|v| v as usize);
            let mut b = a;
            a[axis] = 0;
            b[axis] = 1;
            let index = |q: [usize; 3]| (q[2] * 2 + q[1]) * 2 + q[0];
            assert!(values[index(a)] * values[index(b)] < 0.0);
        }
    }
}

#[test]
fn anisotropic_plane_has_shared_indices_correct_area_and_outward_normals() {
    let values = sample([4, 3, 4], |x, _, _| x as f32 - 0.25);
    let mesh = extract(
        [4, 3, 4],
        &values,
        IsosurfaceOptions {
            origin: [10.0, 20.0, 30.0],
            spacing: [2.0, 3.0, 4.0],
            ..Default::default()
        },
    );
    assert_eq!(mesh.vertices.len(), 12);
    assert_eq!(mesh.triangles.len(), 12);
    let mut area = 0.0;
    for ids in mesh.triangles {
        let [a, b, c] = ids.map(|i| mesh.vertices[i]);
        for p in [a, b, c] {
            assert_eq!(p[0], 10.5);
        }
        let cross_x = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]);
        assert!(cross_x > 0.0);
        area += cross_x * 0.5;
    }
    assert_eq!(area, 72.0);
}

#[test]
fn exact_iso_vertices_do_not_create_zero_area_triangles() {
    let values = sample([3; 3], |x, y, z| (x + y + z) as f32 - 2.0);
    let mesh = extract([3; 3], &values, Default::default());
    assert!(!mesh.triangles.is_empty());
    let mut unique = alloc::collections::BTreeSet::new();
    for p in &mesh.vertices {
        assert!(unique.insert(p.map(f32::to_bits)));
    }
    for ids in mesh.triangles {
        assert_ne!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        assert_ne!(ids[0], ids[2]);
    }
}

#[test]
fn closed_sphere_has_two_uses_per_edge_and_bounded_radial_error() {
    let n = 17;
    let radius = 5.3f32;
    let values = sample([n; 3], |x, y, z| {
        let p = [x, y, z].map(|v| v as f32 - 8.0);
        p.iter().map(|v| v * v).sum::<f32>() - radius * radius
    });
    let mesh = extract([n; 3], &values, Default::default());
    let mut uses = BTreeMap::<[usize; 2], usize>::new();
    let mut volume = 0.0f64;
    for ids in &mesh.triangles {
        for [a, b] in [[ids[0], ids[1]], [ids[1], ids[2]], [ids[2], ids[0]]] {
            *uses.entry([a.min(b), a.max(b)]).or_default() += 1;
        }
        let [a, b, c] = ids.map(|i| mesh.vertices[i].map(|v| f64::from(v) - 8.0));
        volume += (a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0]))
            / 6.0;
    }
    assert!(uses.values().all(|n| *n == 2));
    for p in mesh.vertices {
        let r = p.iter().map(|v| (v - 8.0) * (v - 8.0)).sum::<f32>().sqrt();
        assert!((r - radius).abs() < 0.03);
    }
    let sphere = 4.0 / 3.0 * core::f64::consts::PI * f64::from(radius).powi(3);
    assert!(volume > sphere * 0.96 && volume < sphere);
}

#[test]
fn malformed_inputs_and_each_budget_fail_without_partial_mesh() {
    let values = [0.0; 8];
    let grid = ScalarGrid {
        dimensions: [2; 3],
        values: &values,
    };
    assert_eq!(
        marching_cubes(
            ScalarGrid {
                dimensions: [0, 2, 2],
                ..grid
            },
            Default::default()
        ),
        Err(IsosurfaceError::InvalidDimensions)
    );
    assert_eq!(
        marching_cubes(
            ScalarGrid {
                values: &values[..7],
                ..grid
            },
            Default::default()
        ),
        Err(IsosurfaceError::InvalidDimensions)
    );
    assert_eq!(
        marching_cubes(
            grid,
            IsosurfaceOptions {
                iso_level: f32::NAN,
                ..Default::default()
            }
        ),
        Err(IsosurfaceError::NonFiniteValue)
    );
    assert_eq!(
        marching_cubes(
            grid,
            IsosurfaceOptions {
                origin: [1e30; 3],
                ..Default::default()
            }
        ),
        Err(IsosurfaceError::InvalidCoordinates)
    );
    let values = sample([2; 3], |x, _, _| x as f32 - 0.5);
    for limit in 0..4 {
        let mut options = IsosurfaceOptions::default();
        match limit {
            0 => options.limits.max_cells = 0,
            1 => options.limits.max_cache_entries = 31,
            2 => options.limits.max_vertices = 3,
            _ => options.limits.max_triangles = 1,
        }
        assert_eq!(
            marching_cubes(
                ScalarGrid {
                    values: &values,
                    ..grid
                },
                options
            ),
            Err(IsosurfaceError::Capacity)
        );
    }
}

#[test]
fn extreme_finite_scalar_difference_does_not_overflow() {
    let values = sample([2; 3], |x, _, _| if x == 0 { -f32::MAX } else { f32::MAX });
    let mesh = extract([2; 3], &values, Default::default());
    assert_eq!(mesh.triangles.len(), 2);
    assert!(mesh.vertices.iter().all(|p| p[0] == 0.5));
}

#[test]
fn empty_field_is_valid_empty_mesh() {
    for value in [-1.0, 0.0, 1.0] {
        let mesh = extract([3; 3], &[value; 27], Default::default());
        assert!(mesh.vertices.is_empty());
        assert!(mesh.triangles.is_empty());
    }
}

#[test]
fn rolling_cache_budget_does_not_grow_with_depth() {
    let values = sample([3, 4, 80], |x, _, _| x as f32 - 0.25);
    let mesh = extract(
        [3, 4, 80],
        &values,
        IsosurfaceOptions {
            limits: IsosurfaceLimits {
                max_cache_entries: 8 * 3 * 4,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(mesh.vertices.len(), 4 * 80);
    assert_eq!(mesh.triangles.len(), 2 * 3 * 79);
}

#[test]
fn nonfinite_samples_and_dimension_overflow_are_explicit_errors() {
    assert_eq!(
        marching_cubes(
            ScalarGrid {
                dimensions: [usize::MAX, 2, 2],
                values: &[]
            },
            Default::default()
        ),
        Err(IsosurfaceError::InvalidDimensions)
    );
    for nonfinite in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut values = [1.0; 8];
        values[0] = nonfinite;
        assert_eq!(
            marching_cubes(
                ScalarGrid {
                    dimensions: [2; 3],
                    values: &values
                },
                Default::default()
            ),
            Err(IsosurfaceError::NonFiniteValue)
        );
    }
}
