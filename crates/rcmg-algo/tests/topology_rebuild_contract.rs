//! 布尔三角输出与关联拓扑必须表达同一有向边界；独立体积和边连接oracle。
use rcmg_algo::boolean::{BooleanEngine, BooleanError, Triangle};
use rcmg_core::XYZ;
use rcmg_topo::BooleanOp;
use rcmg_topo::TopologyMesh;
use std::collections::BTreeMap;

fn tetrahedron(scale: f32, offset: XYZ<f32>) -> Vec<Triangle> {
    let points = [
        offset,
        offset + XYZ::new(scale, 0.0, 0.0),
        offset + XYZ::new(0.0, scale, 0.0),
        offset + XYZ::new(0.0, 0.0, scale),
    ];
    // 四面体外向绕序，独立于被测拓扑修补器。
    [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]]
        .map(|[a, b, c]| Triangle::new(points[a], points[b], points[c]))
        .to_vec()
}

fn signed_volume(triangles: &[Triangle], origin: XYZ<f32>) -> f64 {
    triangles
        .iter()
        .map(|triangle| {
            let [a, b, c] = triangle.vertices.map(|point| {
                [
                    f64::from(point.x) - f64::from(origin.x),
                    f64::from(point.y) - f64::from(origin.y),
                    f64::from(point.z) - f64::from(origin.z),
                ]
            });
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0
        })
        .sum()
}

fn assert_closed_connected_tetrahedron(mesh: &TopologyMesh) {
    assert_eq!(mesh.vertices.len(), 4);
    assert_eq!(mesh.faces.len(), 4);
    let mut edge_usage = BTreeMap::<(usize, usize), (usize, i32)>::new();
    for face in &mesh.faces {
        let [a, b, c] = face.vertices;
        for (from, to) in [(a, b), (b, c), (c, a)] {
            assert!(from < mesh.vertices.len() && to < mesh.vertices.len() && from != to);
            let usage = edge_usage.entry((from.min(to), from.max(to))).or_default();
            usage.0 += 1;
            usage.1 += if from < to { 1 } else { -1 };
        }
    }
    assert_eq!(edge_usage.len(), 6);
    assert!(
        edge_usage
            .values()
            .all(|&(count, orientation)| count == 2 && orientation == 0)
    );
    let mut reached = [false; 4];
    reached[0] = true;
    for _ in 0..4 {
        for &(a, b) in edge_usage.keys() {
            if reached[a] || reached[b] {
                reached[a] = true;
                reached[b] = true;
            }
        }
    }
    assert!(reached.into_iter().all(|value| value));
}

fn verify_identity(scale: f32, tolerance: f32, offset: XYZ<f32>) {
    let original = tetrahedron(scale, offset);
    let expected = signed_volume(&original, offset);
    assert!(expected > 0.0);
    for operation in [
        BooleanOp::Union,
        BooleanOp::Difference,
        BooleanOp::SymmetricDifference,
    ] {
        let result = BooleanEngine::new(tolerance)
            .execute(original.clone(), vec![], operation)
            .unwrap();
        let mesh = result.mesh.as_ref().expect("默认重建应返回关联拓扑");
        let triangle_volume = signed_volume(&result.triangles, offset);
        let mesh_volume = signed_volume(&mesh.to_triangles(), offset);
        assert_eq!(result.triangles.len(), 4);
        assert_eq!(
            mesh.faces.len(),
            result.triangles.len(),
            "scale={scale}, tolerance={tolerance}, op={operation:?}, triangle_volume={triangle_volume}, mesh_volume={mesh_volume}, diagnostics={:?}",
            result.diagnostics
        );
        assert!((triangle_volume / expected - 1.0).abs() < 1e-6);
        assert!((mesh_volume / expected - 1.0).abs() < 1e-6);
        assert_closed_connected_tetrahedron(mesh);
        assert_eq!(result.diagnostics.output_triangles, mesh.faces.len());
        assert_eq!(result.diagnostics.removed_degenerate, 0);
        assert_eq!(result.diagnostics.removed_duplicate, 0);
        assert_eq!(result.diagnostics.removed_internal, 0);
    }
}

#[test]
fn small_closed_tetrahedron_empty_set_identity_preserves_topology() {
    verify_identity(1e-3, 1e-6, XYZ::ZERO);
}

#[test]
fn paired_model_and_tolerance_scales_keep_the_same_material_and_connectivity() {
    for scale in [1e-4_f32, 1e-2, 1.0, 1e3] {
        verify_identity(scale, scale * 1e-4, XYZ::new(3.0, -2.0, 5.0) * scale);
    }
}

#[test]
fn admissible_weld_tolerances_cannot_add_an_unreported_area_cutoff() {
    for tolerance in [1e-8_f32, 1e-7, 1e-6] {
        verify_identity(1e-3, tolerance, XYZ::ZERO);
    }
}

#[test]
fn normal_scale_identity_is_a_control_for_the_small_model_failure() {
    verify_identity(1.0, 1e-6, XYZ::ZERO);
}

#[test]
fn truly_degenerate_and_nonfinite_operands_remain_explicitly_invalid() {
    for triangle in [
        Triangle::new(XYZ::ZERO, XYZ::X, XYZ::new(2.0, 0.0, 0.0)),
        Triangle::new(XYZ::ZERO, XYZ::ZERO, XYZ::Y),
        Triangle::new(XYZ::ZERO, XYZ::X, XYZ::new(0.0, f32::NAN, 0.0)),
    ] {
        assert!(matches!(
            BooleanEngine::new(1e-6).execute(vec![triangle], vec![], BooleanOp::Union),
            Err(BooleanError::InvalidGeometry)
        ));
    }
}

#[test]
fn legitimate_empty_intersection_keeps_both_representations_empty() {
    let result = BooleanEngine::new(1e-6)
        .execute(tetrahedron(1.0, XYZ::ZERO), vec![], BooleanOp::Intersection)
        .unwrap();
    assert!(result.triangles.is_empty());
    assert!(result.mesh.unwrap().faces.is_empty());
    assert_eq!(result.diagnostics.output_triangles, 0);
}

#[test]
fn welding_two_corners_together_is_an_explicit_failure() {
    // 原三角形有正面积，但用户公差会合并前两个角点；不能返回空拓扑假成功。
    let triangle = Triangle::new(XYZ::ZERO, XYZ::new(1e-5, 0.0, 0.0), XYZ::Y);
    assert!(matches!(
        BooleanEngine::new(1e-4).execute(vec![triangle], vec![], BooleanOp::Union),
        Err(BooleanError::TopologyFailed)
    ));
}

#[test]
fn welding_to_an_earlier_point_cannot_silently_make_a_face_collinear() {
    // 第二面的三个索引仍然不同，但中间角点焊接到首面的(1,0,0)后恰好共线。
    let triangles = vec![
        Triangle::new(XYZ::X, XYZ::new(5.0, 0.0, 0.0), XYZ::new(5.0, 5.0, 0.0)),
        Triangle::new(XYZ::ZERO, XYZ::new(1.0, 5e-5, 0.0), XYZ::new(2.0, 0.0, 0.0)),
    ];
    assert!(matches!(
        BooleanEngine::new(1e-4).execute(triangles, vec![], BooleanOp::Union),
        Err(BooleanError::TopologyFailed)
    ));
}
