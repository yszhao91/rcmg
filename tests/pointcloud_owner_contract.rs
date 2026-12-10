//! Root直接导出原Algo类型和执行体；点云不再借AI领域转发。
#![cfg(feature = "algorithm")]
use rcmg::{
    algorithmic::generic::pointcloud::icp::{ICPOptions, IcpTarget, icp},
    architecture::{CAPABILITY_BOUNDARIES, Capability},
};
use rcmg_core::XYZ;

#[test]
fn pointcloud_has_one_registered_generic_owner() {
    let owners: Vec<_> = CAPABILITY_BOUNDARIES
        .iter()
        .filter(|b| b.capability == Capability::PointCloudAlgorithms)
        .collect();
    assert_eq!(owners.len(), 1);
    assert_eq!(owners[0].owner, "rcmg-algo");
    assert_eq!(owners[0].canonical_path, "algorithmic::generic::pointcloud");
    assert_eq!(
        core::any::TypeId::of::<IcpTarget>(),
        core::any::TypeId::of::<rcmg_algo::pointcloud::icp::IcpTarget>()
    );
}
#[test]
fn root_consumes_original_prepared_f64_icp_without_an_adapter_kernel() {
    let source = [
        XYZ::new(0.0_f64, 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 2., 0.),
        XYZ::new(0., 0., 3.),
    ];
    let points = source.map(|p| p + XYZ::new(0.1, -0.2, 0.3));
    let target = IcpTarget::new(&points, 4).unwrap();
    let report = icp(&source, &target, ICPOptions::default()).unwrap();
    assert!(report.result.error < 1e-9);
}
