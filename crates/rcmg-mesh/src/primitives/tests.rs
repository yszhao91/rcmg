use super::*;
use rcmg_core::XYZ;
use rcmg_geometry::Capsule;

fn capsule(a: [f32; 3], b: [f32; 3], radius: f32) -> Capsule {
    Capsule::new(
        XYZ::new(a[0], a[1], a[2]),
        XYZ::new(b[0], b[1], b[2]),
        radius,
    )
}

#[test]
fn capsule_mesh_has_outward_winding_and_finite_uvs_for_vertical_and_arbitrary_axes() {
    for shape in [
        capsule([0.0, -1.0, 0.0], [0.0, 1.0, 0.0], 0.5),
        capsule([-2.0, 3.0, 0.5], [1.0, -1.0, 4.0], 0.75),
    ] {
        let mesh = tessellate_capsule(&shape, 12, 4, CapsuleMeshLimits::default()).unwrap();
        assert_eq!(mesh.vertices.len(), 2 * 12 + 8 * 13);
        assert_eq!(mesh.triangles.len(), 2 * 12 * 8);
        for (triangle_index, triangle) in mesh.triangles.iter().enumerate() {
            let [a, b, c] = triangle.map(|index| mesh.vertices[index as usize].position);
            let [na, nb, nc] = triangle.map(|index| mesh.vertices[index as usize].normal);
            let face_normal = cross_test(sub_test(b, a), sub_test(c, a));
            let average_normal = scale_test(add_test(add_test(na, nb), nc), 1.0 / 3.0);
            assert!(
                dot_test(face_normal, average_normal) > 0.0,
                "triangle {triangle_index} has inward winding: {face_normal:?} / {average_normal:?}"
            );
        }
        assert!(mesh.vertices.iter().all(|vertex| {
            vertex.position.into_iter().all(f32::is_finite)
                && vertex.normal.into_iter().all(f32::is_finite)
                && vertex.uv.into_iter().all(f32::is_finite)
        }));
    }
}

#[test]
fn zero_length_capsule_becomes_a_closed_sphere_mesh() {
    let mesh = tessellate_capsule(
        &capsule([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], 2.0),
        8,
        3,
        CapsuleMeshLimits::default(),
    )
    .unwrap();
    assert_eq!(mesh.vertices.len(), 2 * 8 + 5 * 9);
    assert_eq!(mesh.triangles.len(), 2 * 8 * 5);
    assert!(mesh.vertices.iter().all(|vertex| {
        let offset = sub_test(vertex.position, [1.0, 2.0, 3.0]);
        (length_test(offset) - 2.0).abs() < 1e-5
    }));
}

#[test]
fn capsule_mesh_rejects_invalid_parameters_and_excessive_budgets() {
    assert_eq!(
        tessellate_capsule(
            &capsule([0.0; 3], [0.0, 1.0, 0.0], f32::NAN),
            12,
            4,
            CapsuleMeshLimits::default()
        ),
        Err(CapsuleMeshError::InvalidCapsule)
    );
    assert_eq!(
        tessellate_capsule(
            &capsule([0.0; 3], [0.0, 1.0, 0.0], 1.0),
            12,
            4,
            CapsuleMeshLimits {
                max_vertices: 8,
                ..CapsuleMeshLimits::default()
            }
        ),
        Err(CapsuleMeshError::OutputLimit)
    );
}

fn add_test(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub_test(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale_test(a: [f32; 3], scale: f32) -> [f32; 3] {
    [a[0] * scale, a[1] * scale, a[2] * scale]
}

fn cross_test(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot_test(a: [f32; 3], b: [f32; 3]) -> f64 {
    f64::from(a[0]) * f64::from(b[0])
        + f64::from(a[1]) * f64::from(b[1])
        + f64::from(a[2]) * f64::from(b[2])
}

fn length_test(a: [f32; 3]) -> f64 {
    dot_test(a, a).sqrt()
}
