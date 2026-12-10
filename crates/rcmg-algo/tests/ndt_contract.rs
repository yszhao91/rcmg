//! NDT独立已知刚体、统计单元、预算、精度和原数据保护合同。
use rcmg_algo::pointcloud::{
    PointCloudError,
    ndt::{NdtOptions, NdtTarget, NdtTargetOptions, ndt},
};
use rcmg_core::{Mat4, XYZ, XYZW};
use rcmg_optim::TerminationReason;

fn cloud(scale: f64, origin: f64) -> Vec<XYZ<f64>> {
    let centers = [
        [0., 0., 0.],
        [3., 0., 0.],
        [0., 4., 0.],
        [0., 0., 5.],
        [3., 4., 2.],
    ];
    let mut points = Vec::new();
    for c in centers {
        for j in 1..=6 {
            for axis in 0..3 {
                for sign in [-1., 1.] {
                    let mut p = c;
                    p[axis] += sign * j as f64 * [0.013, 0.017, 0.021][axis];
                    points.push(XYZ::new(
                        origin + scale * p[0],
                        origin + scale * p[1],
                        origin + scale * p[2],
                    ));
                }
            }
        }
    }
    points
}
fn apply(m: Mat4<f64>, p: XYZ<f64>) -> XYZ<f64> {
    let v = m * XYZW::new(p.x, p.y, p.z, 1.);
    XYZ::new(v.x, v.y, v.z)
}
fn rms(a: &[XYZ<f64>], b: &[XYZ<f64>], m: Mat4<f64>) -> f64 {
    (a.iter()
        .zip(b)
        .map(|(&p, &q)| {
            let v = apply(m, p) - q;
            v.x * v.x + v.y * v.y + v.z * v.z
        })
        .sum::<f64>()
        / a.len() as f64)
        .sqrt()
}
#[test]
fn real_ndt_improves_known_rotation_translation_not_just_initial_pose() {
    for (scale, origin) in [(1., 0.), (0.01, 0.), (100., 0.), (1., 1e8)] {
        let target_points = cloud(scale, origin);
        let center = XYZ::new(origin, origin, origin);
        let matrix = Mat4::from_translation(center + XYZ::new(0.08, -0.06, 0.04) * scale)
            * Mat4::from_rotation_z(0.025)
            * Mat4::from_rotation_y(-0.015)
            * Mat4::from_translation(-center);
        let source: Vec<_> = target_points
            .iter()
            .copied()
            .map(|p| apply(matrix, p))
            .collect();
        let copy = source.clone();
        let target = NdtTarget::new(
            &target_points,
            NdtTargetOptions {
                resolution_m: scale,
                ..Default::default()
            },
        )
        .unwrap();
        let initial = target.score(&source, Mat4::identity(), 0.55, 1000).unwrap();
        let result = ndt(
            &source,
            &target,
            NdtOptions {
                maximum_iterations: 120,
                translation_tolerance_m: scale * 1e-8,
                rotation_tolerance_rad: 1e-8,
                ..Default::default()
            },
        )
        .unwrap();
        let error = rms(&source, &target_points, result.transform);
        eprintln!(
            "scale={scale} origin={origin} rms={error} score={} -> {} {:?} {} iterations",
            initial.mean_response,
            result.score.mean_response,
            result.optimization.termination,
            result.optimization.iterations
        );
        assert!(result.score.mean_response > initial.mean_response);
        assert!(error < 0.002 * scale, "actual matrix rms {error}");
        assert_eq!(source, copy);
        assert_eq!(result.score.source_points, source.len());
        assert_eq!(result.score.matched_points, source.len());
        let expected = 0.5 * source.len() as f64 * (27. - result.score.mean_response);
        assert!((expected - result.optimization.cost).abs() < 1e-6);
    }
}
#[test]
fn model_statistics_budget_reuse_and_no_overlap_are_explicit() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<NdtTarget>();
    let p = cloud(1., 0.);
    let t = NdtTarget::new(&p, NdtTargetOptions::default()).unwrap();
    assert_eq!(t.point_count(), 180);
    assert!(t.cell_count() >= 5);
    for c in t.cells() {
        assert!(c.sample_count >= 6);
        assert!(c.covariance_m2.determinant() > 0.);
    }
    let o = NdtOptions {
        maximum_iterations: 1,
        gradient_tolerance: 0.,
        cost_tolerance: 0.,
        ..Default::default()
    };
    let source: Vec<_> = p.iter().map(|v| *v + XYZ::new(0.1, 0.04, -0.03)).collect();
    let a = ndt(&source, &t, o).unwrap();
    let b = ndt(&source, &t, o).unwrap();
    assert_eq!(a.transform, b.transform);
    assert_eq!(a.optimization.termination, TerminationReason::MaxIterations);
    assert_eq!(a.optimization.iterations, 1);
    let remote = NdtOptions {
        initial_transform: Mat4::from_translation(XYZ::new(100., 0., 0.)),
        ..Default::default()
    };
    assert_eq!(
        ndt(&p, &t, remote).unwrap_err(),
        PointCloudError::NoCorrespondences
    );
    assert_eq!(
        t.score(&p, remote.initial_transform, 0.55, 1000)
            .unwrap()
            .mean_response,
        0.
    );
    assert_eq!(
        ndt(
            &p,
            &t,
            NdtOptions {
                maximum_points: 2,
                ..Default::default()
            }
        )
        .unwrap_err(),
        PointCloudError::CapacityExceeded
    );
    assert_eq!(
        NdtTarget::new(
            &p,
            NdtTargetOptions {
                maximum_cells: 1,
                ..Default::default()
            }
        )
        .unwrap_err(),
        PointCloudError::CapacityExceeded
    );
}
#[test]
fn invalid_sparse_degenerate_and_nonrigid_inputs_never_fake_success() {
    let p = cloud(1., 0.);
    let t = NdtTarget::new(&p, NdtTargetOptions::default()).unwrap();
    for ratio in [0., 1., f64::NAN] {
        assert_eq!(
            ndt(
                &p,
                &t,
                NdtOptions {
                    outlier_ratio: ratio,
                    ..Default::default()
                }
            )
            .unwrap_err(),
            PointCloudError::InvalidOptions
        );
    }
    assert_eq!(
        NdtTarget::new(&[XYZ::new(0., 0., 0.); 6], NdtTargetOptions::default()).unwrap_err(),
        PointCloudError::NoDistributions
    );
    let sparse = [
        XYZ::new(0., 0., 0.),
        XYZ::new(3., 0., 0.),
        XYZ::new(0., 3., 0.),
    ];
    assert_eq!(
        NdtTarget::new(&sparse, NdtTargetOptions::default()).unwrap_err(),
        PointCloudError::NoDistributions
    );
    let mut bad = Mat4::identity();
    bad.x_axis.x = -1.;
    assert_eq!(
        ndt(
            &p,
            &t,
            NdtOptions {
                initial_transform: bad,
                ..Default::default()
            }
        )
        .unwrap_err(),
        PointCloudError::InvalidTransform
    );
    let mut bad = p;
    bad[0].z = f64::NAN;
    assert_eq!(
        ndt(&bad, &t, NdtOptions::default()).unwrap_err(),
        PointCloudError::NonFiniteInput
    );
}
