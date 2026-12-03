//! 已保存Scene真实网格与给定f32边界的显示合同；不替代Source/true面积认证。
use super::{
    MeshPresentation, MeshPresentationError, MeshPresentationOptions, build_mesh_presentation,
    build_source_mesh_presentation,
};
use crate::IndexedTriangleMesh;
use alloc::collections::BTreeSet;

mod fixture;

fn options() -> MeshPresentationOptions {
    MeshPresentationOptions {
        repair_winding: false,
        ..Default::default()
    }
}
fn assert_normals(output: &MeshPresentation) {
    assert_eq!(output.corner_normals.len(), output.oriented_triangles.len());
    for corners in &output.corner_normals {
        for normal in corners {
            assert!(normal.iter().all(|v| v.is_finite()));
            let squared: f64 = normal.iter().map(|&v| f64::from(v).powi(2)).sum();
            assert!((squared - 1.).abs() <= 16. * f64::from(f32::EPSILON));
        }
    }
}
fn unchanged(input: &IndexedTriangleMesh, before: &IndexedTriangleMesh) {
    assert_eq!(input.triangles, before.triangles);
    assert_eq!(
        input
            .vertices
            .iter()
            .map(|p| p.map(f32::to_bits))
            .collect::<alloc::vec::Vec<_>>(),
        before
            .vertices
            .iter()
            .map(|p| p.map(f32::to_bits))
            .collect::<alloc::vec::Vec<_>>()
    );
}
fn source_ok(input: &IndexedTriangleMesh) -> MeshPresentation {
    let before = input.clone();
    let output =
        build_source_mesh_presentation(input, options()).expect("有限获证非零Source三角不可丢弃");
    unchanged(input, &before);
    assert_eq!(
        output.triangle_sources,
        (0..input.triangles.len()).collect::<alloc::vec::Vec<_>>()
    );
    assert_eq!(
        output.oriented_triangles, input.triangles,
        "repair=false保每个源三角绕序和索引"
    );
    assert_normals(&output);
    output
}

#[test]
fn actual_scene_37_triangles_keep_sources_35_36_all_eight_faces_and_unit_normals() {
    let input = fixture::mesh();
    assert_eq!([input.vertices.len(), input.triangles.len()], [111, 37]);
    let output = source_ok(&input);
    assert!(output.triangle_sources.contains(&35) && output.triangle_sources.contains(&36));
    let faces: BTreeSet<_> = output
        .triangle_sources
        .iter()
        .map(|&i| fixture::FACE_INDICES[i])
        .collect();
    assert_eq!(faces, (0..8).collect());
    assert_eq!(fixture::FACE_INDICES[36], 7);
    assert!(output.corner_normals.iter().flatten().all(|n| n[2] > 0.));
}

#[test]
fn actual_microtriangle_hits_old_normal_gate_even_when_metric_weld_keeps_points() {
    let all = fixture::mesh();
    let triangle = all.triangles[36];
    let input = IndexedTriangleMesh {
        vertices: triangle.map(|i| all.vertices[i]).to_vec(),
        triangles: alloc::vec![[0, 1, 2]],
    };
    let before = input.clone();
    let metric = MeshPresentationOptions {
        weld_tolerance: 1.0e-12,
        ..options()
    };
    assert_eq!(
        build_mesh_presentation(&input, metric),
        Err(MeshPresentationError::InvalidMesh)
    );
    unchanged(&input, &before);
    source_ok(&input);
}

#[test]
fn source_scales_signed_zero_and_one_ulp_distinct_points_keep_input_identity() {
    for exponent in [-100, -40, 0, 40, 100] {
        let scale = 2.0_f32.powi(exponent);
        let input = IndexedTriangleMesh {
            vertices: alloc::vec![[0., 0., 0.], [scale, 0., 0.], [0., scale, 0.]],
            triangles: alloc::vec![[0, 1, 2]],
        };
        source_ok(&input);
    }
    let input = IndexedTriangleMesh {
        vertices: alloc::vec![
            [-0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [0., -0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [1., 0., 0.],
            [f32::from_bits(1.0_f32.to_bits() + 1), 0., 0.],
            [1., 1., 0.]
        ],
        triangles: alloc::vec![[0, 1, 2], [3, 4, 5], [6, 7, 8]],
    };
    let output = source_ok(&input);
    assert_eq!(
        output
            .vertices
            .iter()
            .map(|p| p.map(f32::to_bits))
            .collect::<alloc::vec::Vec<_>>(),
        input
            .vertices
            .iter()
            .map(|p| p.map(f32::to_bits))
            .collect::<alloc::vec::Vec<_>>()
    );
    let ordinary = IndexedTriangleMesh {
        vertices: alloc::vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
        triangles: alloc::vec![[0, 1, 2]],
    };
    assert!(
        build_mesh_presentation(&ordinary, options()).is_ok(),
        "旧Metric常规三角合同保持"
    );
}

#[test]
fn source_true_collinear_bad_indices_and_nonfinite_are_rejected_without_mutation() {
    let base = IndexedTriangleMesh {
        vertices: alloc::vec![[0., 0., 0.], [1., 1., 1.], [2., 2., 2.]],
        triangles: alloc::vec![[0, 1, 2]],
    };
    let mut cases = alloc::vec![base.clone()];
    let mut same = base.clone();
    same.triangles[0] = [0, 0, 1];
    cases.push(same);
    let mut invalid = base.clone();
    invalid.triangles[0] = [0, 1, 3];
    cases.push(invalid);
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut nonfinite = base.clone();
        nonfinite.vertices[0][0] = value;
        cases.push(nonfinite);
    }
    for input in cases {
        let before = input.clone();
        assert_eq!(
            build_source_mesh_presentation(&input, options()),
            Err(MeshPresentationError::InvalidMesh)
        );
        unchanged(&input, &before);
    }
}
