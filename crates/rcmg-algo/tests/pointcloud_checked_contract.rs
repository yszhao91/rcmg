//! 可恢复错误入口与秩亏合同；失败不以默认方向、NaN 或空结果冒充成功。
use rcmg_algo::pointcloud::{
    PointCloudError,
    icp::{ICPOptions, ICPReport, ICPTermination, IcpTarget},
    normal::try_estimate_normal_pca,
};
use rcmg_core::{XYZ, XYZW};

fn cloud() -> Vec<XYZ<f32>> {
    vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(0.0, 3.0, 0.0),
        XYZ::new(0.0, 0.0, 4.0),
        XYZ::new(-1.0, -2.0, 1.0),
    ]
}

#[test]
fn pca_checked_distinguishes_insufficient_nonfinite_and_degenerate() {
    let origin = XYZ::new(0.0, 0.0, 0.0);
    assert_eq!(
        try_estimate_normal_pca(origin, &[]),
        Err(PointCloudError::InsufficientPoints)
    );
    assert_eq!(
        try_estimate_normal_pca(origin, &[origin; 4]),
        Err(PointCloudError::Degenerate)
    );
    let mut points = cloud();
    points[0].z = f32::INFINITY;
    assert_eq!(
        try_estimate_normal_pca(origin, &points),
        Err(PointCloudError::NonFiniteInput)
    );
}

#[test]
fn checked_icp_rejects_missing_targets_invalid_options_and_rank_one() {
    let points = cloud();
    for (source, target) in [(&points[..], &[][..]), (&[][..], &points[..])] {
        assert_eq!(
            try_icp(source, target, 10, 1e-6).unwrap_err(),
            PointCloudError::InsufficientPoints
        );
    }
    for (iterations, tolerance) in [(0, 1e-6), (10, f32::NAN), (10, -1.0)] {
        assert_eq!(
            try_icp(&points, &points, iterations, tolerance).unwrap_err(),
            PointCloudError::InvalidOptions
        );
    }
    let line: Vec<_> = (-2..=2).map(|i| XYZ::new(i as f32, 0.0, 0.0)).collect();
    assert_eq!(
        try_icp(&line, &line, 10, 1e-6).unwrap_err(),
        PointCloudError::Degenerate
    );
    let mut bad = points.clone();
    bad[1].x = f32::NAN;
    assert_eq!(
        try_icp(&bad, &points, 10, 1e-6).unwrap_err(),
        PointCloudError::NonFiniteInput
    );
}

#[test]
fn checked_icp_accepts_rank_two_geometry_and_keeps_a_proper_rotation() {
    let source = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(0.0, 3.0, 0.0),
        XYZ::new(-1.0, -0.7, 0.0),
    ];
    let angle = 0.1_f32;
    let target: Vec<_> = source
        .iter()
        .map(|p| XYZ::new(p.x + 0.2, p.y * angle.cos() - 0.1, p.y * angle.sin() + 0.3))
        .collect();
    let report = try_icp(&source, &target, 5, 1e-5).unwrap();
    assert_eq!(report.termination, ICPTermination::Converged);
    assert!(report.result.error < 1e-5);
    assert!((report.result.transform.determinant() - 1.0).abs() < 2e-5);
    for (p, expected) in source.iter().zip(&target) {
        let moved = report.result.transform * XYZW::new(p.x, p.y, p.z, 1.0);
        assert!((XYZ::new(moved.x, moved.y, moved.z) - *expected).length() < 2e-5);
    }
}

#[test]
fn checked_icp_iteration_limit_is_reported_separately_from_convergence() {
    let source = cloud();
    let mut target = source.clone();
    target[0].x += 0.12;
    target[1].z -= 0.07;
    let report = try_icp(&source, &target, 1, 1e-12).unwrap();
    assert_eq!(report.termination, ICPTermination::IterationLimit);
    assert_eq!(report.result.iterations, 1);
    assert!(report.result.error.is_finite() && report.result.error > 0.0);
}

#[test]
fn pca_is_scale_invariant_for_tiny_and_large_finite_inputs() {
    for scale in [1e-30_f32, 1.0, 1e30] {
        let points = [
            XYZ::new(0.0, -2.0, -1.0),
            XYZ::new(0.0, 3.0, -1.0),
            XYZ::new(0.0, 2.0, 4.0),
            XYZ::new(0.0, -1.0, 3.0),
        ]
        .map(|p| p * scale);
        let normal = try_estimate_normal_pca(points[0], &points).unwrap();
        assert!(normal.x.abs() > 0.99999);
    }
}

// 错误场景仍检查真实Owner错误，不以成功空结果替代。
fn try_icp(
    source: &[XYZ<f32>],
    target: &[XYZ<f32>],
    iterations: usize,
    tolerance: f32,
) -> Result<ICPReport, PointCloudError> {
    let target = IcpTarget::new(target, 1_000_000)?;
    rcmg_algo::pointcloud::icp::icp(
        source,
        &target,
        ICPOptions {
            maximum_iterations: iterations,
            tolerance_m: tolerance,
            ..Default::default()
        },
    )
}
