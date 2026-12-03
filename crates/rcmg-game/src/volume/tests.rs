use super::*;
use crate::Vec3;

#[test]
fn test_voxel_grid() {
    let mut grid = VoxelGrid::new(10, 10, 10);
    grid.set(5, 5, 5, 1.0);
    assert_eq!(grid.get(5, 5, 5), 1.0);
}

#[test]
fn test_voxel_sample() {
    let mut grid = VoxelGrid::new(10, 10, 10);
    grid.set(5, 5, 5, 1.0);
    let value = grid.sample(5.5, 5.5, 5.5);
    assert!(value > 0.0 && value < 1.0);
}

#[test]
fn test_sdf_sphere() {
    let center = Vec3::ZERO;
    let point = Vec3::new(2.0, 0.0, 0.0);
    let dist = sdf::sphere(point, center, 1.0);
    assert!((dist - 1.0).abs() < 1e-5);
}

#[test]
fn test_sdf_operations() {
    let d1 = 1.0;
    let d2 = 2.0;
    assert_eq!(sdf::union(d1, d2), 1.0);
    assert_eq!(sdf::intersection(d1, d2), 2.0);
}

#[test]
fn test_ray_march() {
    let density =
        volume_sampling::ray_march(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 10.0, 0.1, |_| 0.1);
    assert!(density > 0.0);
}

#[test]
fn test_sphere_sampling() {
    let samples = volume_sampling::sample_sphere(Vec3::ZERO, 1.0, 100, 42);
    assert_eq!(samples.len(), 100);

    // 验证所有点都在球内
    for sample in &samples {
        assert!(sample.length() <= 1.0);
    }
}
