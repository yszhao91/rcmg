//! 点云公共 API 的独立解析回归；坐标沿输入单位，不依赖待测分解产生期望。
use rcmg_algo::pointcloud::{estimate_normal_pca, estimate_normals_knn, estimate_normals_radius};
use rcmg_core::{Mat4, XYZ};

fn normal_parallel(actual: XYZ<f32>, expected: XYZ<f32>) {
    assert!(actual.x.is_finite() && actual.y.is_finite() && actual.z.is_finite());
    assert!((actual.length() - 1.0).abs() < 2.0e-5);
    // PCA 本身不决定法线正负；朝向由既有 viewpoint API 单独处理。
    assert!(actual.dot(expected.normalize()).abs() > 1.0 - 2.0e-5);
}

fn plane_points(first: XYZ<f32>, second: XYZ<f32>) -> Vec<XYZ<f32>> {
    [-2.0, -0.5, 1.0, 2.5]
        .into_iter()
        .flat_map(|u| [-1.5, 0.0, 2.0].map(|v| first * u + second * v))
        .collect()
}

#[test]
fn pca_xy_yz_and_oblique_planes_have_the_analytic_normal() {
    for (u, v, expected) in [
        (
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        ),
        (
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
        ),
        (
            XYZ::new(1.0, 0.0, 2.0),
            XYZ::new(0.0, 1.0, -3.0),
            XYZ::new(-2.0, 3.0, 1.0),
        ),
    ] {
        let points = plane_points(u, v);
        let normal = estimate_normal_pca(XYZ::new(0.0, 0.0, 0.0), &points).unwrap();
        normal_parallel(normal, expected);
    }
}

#[test]
fn pca_preserves_a_resolvable_thin_plane() {
    let thin = plane_points(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 0.001));
    let normal = estimate_normal_pca(XYZ::new(0.0, 0.0, 0.0), &thin).unwrap();
    normal_parallel(normal, XYZ::new(1.0, 0.0, 0.0));
}

#[test]
fn pca_rejects_rank_one_or_zero_instead_of_inventing_a_normal() {
    let line: Vec<_> = (-3..=3)
        .map(|i| XYZ::new(i as f32, 2.0 * i as f32, 0.0))
        .collect();
    assert!(
        estimate_normal_pca(line[0], &line).is_none(),
        "直线不能唯一确定法线"
    );
    let repeated = vec![XYZ::new(1.0, 2.0, 3.0); 5];
    assert!(
        estimate_normal_pca(repeated[0], &repeated).is_none(),
        "重合点不能确定法线"
    );
}

#[test]
fn pca_rejects_nonfinite_neighborhoods_instead_of_publishing_a_normal() {
    let mut points = plane_points(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 1.0, 0.0));
    points[3].z = f32::NAN;
    assert!(estimate_normal_pca(points[0], &points).is_none());
}

#[test]
fn both_neighborhood_adapters_preserve_yz_plane_normals() {
    let points = plane_points(XYZ::new(0.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    for normals in [
        estimate_normals_knn(&points, points.len() - 1),
        estimate_normals_radius(&points, 20.0),
    ] {
        assert_eq!(normals.len(), points.len());
        for normal in normals {
            normal_parallel(normal, XYZ::new(1.0, 0.0, 0.0));
        }
    }
}

fn source_cloud() -> Vec<XYZ<f32>> {
    [
        [0.0, 0.0, 0.0],
        [2.0, 0.2, 0.1],
        [-0.4, 3.0, 0.2],
        [0.1, -0.6, 4.0],
        [-2.0, -1.0, 0.7],
        [1.4, 1.3, -2.7],
        [-1.1, 2.2, 2.5],
    ]
    .map(|p| XYZ::new(p[0], p[1], p[2]))
    .to_vec()
}

fn known_rigid(p: XYZ<f32>) -> XYZ<f32> {
    // 直接按坐标公式依次绕 X/Y/Z 旋转，避免复用待测旋转/矩阵生成器。
    let (sx, cx) = 0.09_f32.sin_cos();
    let (sy, cy) = (-0.07_f32).sin_cos();
    let (sz, cz) = 0.13_f32.sin_cos();
    let a = XYZ::new(p.x, cx * p.y - sx * p.z, sx * p.y + cx * p.z);
    let b = XYZ::new(cy * a.x + sy * a.z, a.y, -sy * a.x + cy * a.z);
    XYZ::new(
        cz * b.x - sz * b.y + 0.05,
        sz * b.x + cz * b.y - 0.03,
        b.z + 0.02,
    )
}

fn apply(matrix: &Mat4<f32>, p: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        matrix.x_axis.x * p.x + matrix.y_axis.x * p.y + matrix.z_axis.x * p.z + matrix.w_axis.x,
        matrix.x_axis.y * p.x + matrix.y_axis.y * p.y + matrix.z_axis.y * p.z + matrix.w_axis.y,
        matrix.x_axis.z * p.x + matrix.y_axis.z * p.y + matrix.z_axis.z * p.z + matrix.w_axis.z,
    )
}

fn assert_unique_initial_correspondences(source: &[XYZ<f32>], target: &[XYZ<f32>]) {
    for (i, point) in source.iter().enumerate() {
        let expected = (*point - target[i]).length_squared();
        assert!(
            target
                .iter()
                .enumerate()
                .all(|(j, other)| i == j || (*point - *other).length_squared() > expected + 0.1)
        );
    }
}

#[test]
fn one_icp_update_recovers_a_known_rigid_fit_when_correspondences_are_unique() {
    let source = source_cloud();
    let target: Vec<_> = source.iter().copied().map(known_rigid).collect();
    assert_unique_initial_correspondences(&source, &target);
    let result = icp(&source, &target, 1, 1.0e-7);
    for (point, expected) in source.iter().zip(&target) {
        assert!((apply(&result.transform, *point) - *expected).length() < 2.0e-4);
    }
}

#[test]
fn rigid_fit_is_independent_of_point_storage_order() {
    let original = source_cloud();
    let target: Vec<_> = original.iter().copied().map(known_rigid).collect();
    let mut permuted = original.clone();
    permuted.rotate_left(3);
    let mut target_permuted = target.clone();
    target_permuted.reverse();
    let first = icp(&original, &target, 1, 1.0e-7);
    let second = icp(&permuted, &target_permuted, 1, 1.0e-7);
    for point in original {
        assert!(
            (apply(&first.transform, point) - apply(&second.transform, point)).length() < 2.0e-4
        );
        assert!((apply(&second.transform, point) - known_rigid(point)).length() < 2.0e-4);
    }
}

#[test]
fn icp_reports_residual_for_the_returned_transform_at_iteration_budget() {
    let source = source_cloud();
    let target: Vec<_> = source.iter().copied().map(known_rigid).collect();
    let result = icp(&source, &target, 1, 1.0e-7);
    let measured = (source
        .iter()
        .map(|point| {
            let moved = apply(&result.transform, *point);
            target
                .iter()
                .map(|other| (moved - *other).length_squared())
                .fold(f32::INFINITY, f32::min)
        })
        .sum::<f32>()
        / source.len() as f32)
        .sqrt();
    assert!(
        (result.error - measured).abs() < 2.0e-5,
        "reported={}, measured={measured}",
        result.error
    );
}

// 保留原独立解析场景，通过新准备合同调用唯一执行体。
fn icp(
    source: &[XYZ<f32>],
    target: &[XYZ<f32>],
    iterations: usize,
    tolerance: f32,
) -> rcmg_algo::pointcloud::icp::ICPResult {
    use rcmg_algo::pointcloud::icp::{ICPOptions, IcpTarget};
    let target = IcpTarget::new(target, 1_000_000).unwrap();
    rcmg_algo::pointcloud::icp::icp(
        source,
        &target,
        ICPOptions {
            maximum_iterations: iterations,
            tolerance_m: tolerance,
            ..Default::default()
        },
    )
    .unwrap()
    .result
}
