//! 旧公开入口的独立数值反例；零步长反例有回调硬限，不会让测试挂死。
use rcmg_game::{
    volume::{volume_sampling::ray_march, VoxelGrid},
    Vec3,
};
use std::cell::Cell;

#[test]
fn voxel_samples_use_zero_extended_trilinear_boundary() {
    let mut grid = VoxelGrid::new(2, 2, 2);
    grid.set(0, 0, 0, 2.0);
    grid.set(1, 0, 0, 4.0);
    assert_eq!(grid.sample(-0.5, 0.0, 0.0), 1.0);
    assert_eq!(grid.sample(1.5, 0.0, 0.0), 2.0);
    assert_eq!(grid.sample(-2.0, 0.0, 0.0), 0.0);
}

#[test]
fn empty_voxel_field_samples_as_zero_without_index_underflow() {
    let grid = VoxelGrid::new(0, 2, 2);
    assert_eq!(grid.sample(0.0, 0.0, 0.0), 0.0);
}

#[test]
fn ray_march_clips_the_last_interval_to_actual_distance() {
    let value = ray_march(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 1.0, 0.6, |_| 0.25);
    assert!((value - 0.25).abs() < 1e-6, "积分不能超过给定路程：{value}");
}

#[test]
fn invalid_step_is_rejected_before_density_callback() {
    for step in [0.0, -0.1, f32::NAN] {
        let calls = Cell::new(0usize);
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ray_march(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 1.0, step, |_| {
                calls.set(calls.get() + 1);
                assert!(calls.get() <= 3, "反例回调硬限，保护旧算法不会无限循环");
                0.0
            })
        }));
        assert_eq!(calls.get(), 0, "非法步长必须在调度前拒绝");
        assert!(
            outcome.is_err(),
            "旧不可失败入口应显式panic，请使用新增try入口处理错误"
        );
    }
}
