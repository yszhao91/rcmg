//! 实际旋转、定位Owner适配和原子历史检查，不以创建对象代替能力验收。
use super::*;
use rcmg_algo::pointcloud::{
    PointCloudError,
    icp::IcpTarget,
    ndt::{NdtOptions, NdtTarget, NdtTargetOptions},
};
use rcmg_core::{Quat, XYZ};

#[test]
fn identity_and_translation_remain_correct() {
    let p = XYZ::new(1., 0., 0.);
    assert_eq!(Pose::identity().transform_point(&p).unwrap(), p);
    assert_eq!(
        Pose::new(XYZ::new(1., 2., 3.), Quat::identity())
            .transform_point(&p)
            .unwrap(),
        XYZ::new(2., 2., 3.)
    );
}
#[test]
fn pose_applies_rotation_and_normalizes_author_quaternion() {
    // 旋转方向有效，即使原四元数长度超过f64最大值也不能在宿主误拒绝。
    let extreme = Pose::new(
        XYZ::new(0., 0., 0.),
        Quat::from_xyzw(f64::MAX, f64::MAX, f64::MAX, f64::MAX),
    );
    let rotated = extreme.transform_point(&XYZ::new(1., 0., 0.)).unwrap();
    assert!((rotated - XYZ::new(0., 1., 0.)).length() < 1e-12);
    let q = Quat::from_rotation_z(core::f64::consts::FRAC_PI_2);
    let p = Pose::new(
        XYZ::new(10., 0., 0.),
        Quat::from_xyzw(q.x * 3., q.y * 3., q.z * 3., q.w * 3.),
    );
    let v = p.transform_point(&XYZ::new(2., 0., 0.)).unwrap();
    assert!((v.x - 10.).abs() < 1e-12 && (v.y - 2.).abs() < 1e-12);
    let bad = Pose::new(XYZ::new(0., 0., 0.), Quat::from_xyzw(0., 0., 0., 0.));
    assert_eq!(bad.to_matrix(), Err(PointCloudError::InvalidTransform));
}
#[test]
fn odometry_composes_body_translation_and_rotation_atomically() {
    let mut o = Odometry::with_history_limit(2);
    o.update(Pose::new(
        XYZ::new(1., 0., 0.),
        Quat::from_rotation_z(core::f64::consts::FRAC_PI_2),
    ))
    .unwrap();
    let bad = Pose::new(XYZ::new(0., 0., 0.), Quat::from_xyzw(0., 0., 0., 0.));
    assert_eq!(o.update(bad), Err(PointCloudError::InvalidTransform));
    assert_eq!(o.get_history().len(), 1);
    o.update(Pose::new(XYZ::new(1., 0., 0.), Quat::identity()))
        .unwrap();
    let p = o.get_pose().transform_point(&XYZ::new(1., 0., 0.)).unwrap();
    assert!((p.x - 1.).abs() < 1e-12 && (p.y - 2.).abs() < 1e-12);
    assert_eq!(
        o.update(Pose::identity()),
        Err(PointCloudError::CapacityExceeded)
    );
    assert_eq!(o.get_history().len(), 2);
}
#[test]
fn icp_adapter_really_changes_pose_and_retains_original_units() {
    let source = [
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 2., 0.),
        XYZ::new(0., 0., 3.),
    ];
    let shift = XYZ::new(0.1, -0.1, 0.05);
    let points = source.map(|p| p + shift);
    let target = IcpTarget::new(&points, 4).unwrap();
    let matcher = IcpMatcher::new(30, 1e-9, 1.);
    let r = matcher.align(&source, &target, Pose::identity()).unwrap();
    assert!(r.result.error < 1e-9);
    assert!((r.result.transform.w_axis.x - shift.x).abs() < 1e-9);
}
#[test]
fn ndt_adapter_uses_gaussian_owner_score_and_no_overlap_is_not_success() {
    let points = [
        XYZ::new(0., 0., 0.),
        XYZ::new(0.2, 0., 0.),
        XYZ::new(0., 0.2, 0.),
        XYZ::new(0., 0., 0.2),
        XYZ::new(0.2, 0.2, 0.),
        XYZ::new(0.2, 0., 0.2),
    ];
    let target = NdtTarget::new(&points, NdtTargetOptions::default()).unwrap();
    let matcher = NdtMatcher::new(NdtOptions::default());
    let r = matcher.align(&points, &target, Pose::identity()).unwrap();
    assert_eq!(r.score.source_points, 6);
    assert!(r.score.mean_response > 0.);
    let remote = Pose::new(XYZ::new(100., 0., 0.), Quat::identity());
    assert_eq!(
        matcher.align(&points, &target, remote).unwrap_err(),
        PointCloudError::NoCorrespondences
    );
}
