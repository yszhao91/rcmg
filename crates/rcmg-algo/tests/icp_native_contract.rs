//! 原生f64、公开矩阵误差与准备生命周期的独立解析合同。
use rcmg_algo::pointcloud::{
    PointCloudError,
    icp::{ICPOptions, ICPTermination, IcpTarget, icp},
};
use rcmg_core::{Mat4, XYZ, XYZW};

fn cloud(scale: f64, anchor: f64) -> Vec<XYZ<f64>> {
    [
        [0., 0., 0.],
        [1., 0., 0.],
        [0., 2., 0.],
        [0., 0., 3.],
        [2., -1., 0.5],
        [-1., -2., 1.5],
        [0.3, 1.2, -0.9],
        [-2.5, 0.5, 2.],
    ]
    .map(|p| {
        XYZ::new(
            anchor + p[0] * scale,
            anchor + p[1] * scale,
            anchor + p[2] * scale,
        )
    })
    .to_vec()
}
fn known(p: XYZ<f64>, anchor: f64, scale: f64) -> XYZ<f64> {
    let (s, c) = 0.07_f64.sin_cos();
    let (sb, cb) = (-0.05_f64).sin_cos();
    let q = p - XYZ::new(anchor, anchor, anchor);
    let x = c * q.x - s * q.y;
    let y = s * q.x + c * q.y;
    XYZ::new(
        anchor + x + 0.2 * scale,
        anchor + cb * y - sb * q.z - 0.1 * scale,
        anchor + sb * y + cb * q.z + 0.15 * scale,
    )
}
fn apply(m: Mat4<f64>, p: XYZ<f64>) -> XYZ<f64> {
    let q = m * XYZW::new(p.x, p.y, p.z, 1.);
    XYZ::new(q.x, q.y, q.z)
}
fn brute_rms(source: &[XYZ<f64>], target: &[XYZ<f64>], m: Mat4<f64>) -> f64 {
    (source
        .iter()
        .map(|&p| {
            let p = apply(m, p);
            target
                .iter()
                .map(|q| (p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2))
                .fold(f64::INFINITY, f64::min)
        })
        .sum::<f64>()
        / source.len() as f64)
        .sqrt()
}

#[test]
fn native_f64_preserves_sub_f32_features_and_known_rigid_geometry() {
    for (scale, anchor, tolerance) in [
        (1e-3, 0., 1e-10),
        (1., 0., 1e-9),
        (1e3, 0., 1e-6),
        (0.125, 1e8, 2e-6),
    ] {
        let source = cloud(scale, anchor);
        let target: Vec<_> = source
            .iter()
            .copied()
            .map(|p| known(p, anchor, scale))
            .collect();
        let prepared = IcpTarget::new(&target, 1000).unwrap();
        let report = icp(
            &source,
            &prepared,
            ICPOptions {
                maximum_iterations: 20,
                tolerance_m: tolerance,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(report.termination, ICPTermination::Converged, "{report:?}");
        assert_eq!(report.matched_points, source.len());
        for (&p, &expected) in source.iter().zip(&target) {
            let d = apply(report.result.transform, p) - expected;
            assert!(d.length() < tolerance * 2., "{scale} {anchor}: {d:?}");
        }
        let measured = brute_rms(&source, &target, report.result.transform);
        assert!((measured - report.result.error).abs() < tolerance * 1e-3 + 1e-15);
        if anchor != 0. {
            assert_ne!(source[0].x, source[1].x);
            assert_eq!(source[0].x as f32, source[1].x as f32);
        }
    }
}

#[test]
fn prepared_target_is_immutable_reusable_and_concurrently_readable() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<IcpTarget>();
    let target = cloud(1., 0.);
    let original = target.clone();
    let prepared = IcpTarget::new(&target, 100).unwrap();
    for shift in [-0.3, 0.2] {
        let source: Vec<_> = target
            .iter()
            .map(|p| *p + XYZ::new(shift, 0.2, -0.1))
            .collect();
        let before = source.clone();
        let report = icp(&source, &prepared, ICPOptions::default()).unwrap();
        assert_eq!(report.termination, ICPTermination::Converged);
        assert_eq!(source, before);
        assert_eq!(prepared.point_count(), target.len());
        assert_eq!(target, original);
    }
}

#[test]
fn explicit_initial_pose_and_closed_correspondence_gate_are_respected() {
    let source = cloud(1., 0.);
    let shifted: Vec<_> = source.iter().map(|p| *p + XYZ::new(100., 0., 0.)).collect();
    let target = IcpTarget::new(&shifted, 100).unwrap();
    let o = ICPOptions {
        initial_transform: Some(Mat4::identity()),
        maximum_correspondence_distance_m: Some(0.01),
        ..Default::default()
    };
    assert_eq!(
        icp(&source, &target, o).unwrap_err(),
        PointCloudError::NoCorrespondences
    );
    // 不给初值才走明确的质心初始化；不能忽略作者提供的初值而强制重居中。
    assert_eq!(
        icp(&source, &target, ICPOptions::default())
            .unwrap()
            .termination,
        ICPTermination::Converged
    );
    let exact = IcpTarget::new(&source, 100).unwrap();
    let r = icp(
        &source,
        &exact,
        ICPOptions {
            initial_transform: Some(Mat4::identity()),
            maximum_correspondence_distance_m: Some(0.),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(r.result.error, 0.);
    assert_eq!(r.matched_points, source.len());
}

#[test]
fn update_budget_reports_real_returned_error_and_partial_termination() {
    let source = cloud(1., 0.);
    let mut target = source.clone();
    target[0].x += 0.12;
    target[1].z -= 0.07;
    let prepared = IcpTarget::new(&target, 100).unwrap();
    let r = icp(
        &source,
        &prepared,
        ICPOptions {
            maximum_iterations: 1,
            tolerance_m: 1e-12,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(r.termination, ICPTermination::IterationLimit);
    assert_eq!(r.result.iterations, 1);
    assert!((r.result.error - brute_rms(&source, &target, r.result.transform)).abs() < 1e-14);
    let r = icp(
        &source,
        &prepared,
        ICPOptions {
            maximum_iterations: 100,
            tolerance_m: 1e-10,
            ..Default::default()
        },
    )
    .unwrap();
    assert_ne!(r.termination, ICPTermination::Converged);
    assert!(r.result.error > 1e-4);
}

#[test]
fn malformed_transform_capacity_and_nonfinite_data_are_not_successful_identity() {
    let source = cloud(1., 0.);
    let target = IcpTarget::new(&source, 100).unwrap();
    assert_eq!(
        IcpTarget::new(&source, 3).unwrap_err(),
        PointCloudError::CapacityExceeded
    );
    assert_eq!(
        icp(
            &source,
            &target,
            ICPOptions {
                maximum_points: 3,
                ..Default::default()
            }
        )
        .unwrap_err(),
        PointCloudError::CapacityExceeded
    );
    for mut m in [
        Mat4::from_scale(XYZ::new(2., 1., 1.)),
        Mat4::from_scale(XYZ::new(-1., 1., 1.)),
        Mat4::identity(),
    ] {
        if m == Mat4::identity() {
            m.x_axis.w = 1.;
        }
        assert_eq!(
            icp(
                &source,
                &target,
                ICPOptions {
                    initial_transform: Some(m),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            PointCloudError::InvalidTransform
        );
    }
    let mut bad = source.clone();
    bad[0].z = f64::NAN;
    assert_eq!(
        IcpTarget::new(&bad, 100).unwrap_err(),
        PointCloudError::NonFiniteInput
    );
    assert_eq!(
        icp(&bad, &target, ICPOptions::default()).unwrap_err(),
        PointCloudError::NonFiniteInput
    );
}
