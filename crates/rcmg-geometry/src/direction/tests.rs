//! 原模块测试，仅随类型机械迁移。

use super::*;

#[test]
fn test_direction2_new() {
    let dir = Direction2::new(3.0_f32, 4.0);
    assert!((dir.x() - 0.6_f32).abs() < 1e-6_f32);
    assert!((dir.y() - 0.8_f32).abs() < 1e-6_f32);
    assert!((dir.as_vec().length() - 1.0_f32).abs() < 1e-6_f32);
}

#[test]
fn test_direction2_axes() {
    let x = Direction2::<f32>::x_axis();
    assert_eq!(x.x(), 1.0);
    assert_eq!(x.y(), 0.0);

    let y = Direction2::<f32>::y_axis();
    assert_eq!(y.x(), 0.0);
    assert_eq!(y.y(), 1.0);
}

#[test]
fn test_direction2_dot() {
    let dir1 = Direction2::<f32>::x_axis();
    let dir2 = Direction2::<f32>::y_axis();
    assert!((dir1.dot(&dir2)).abs() < 1e-6_f32);
}

#[test]
fn test_direction2_angle() {
    let dir1 = Direction2::<f32>::x_axis();
    let dir2 = Direction2::<f32>::y_axis();
    let angle = dir1.angle(&dir2);
    assert!((angle - core::f32::consts::PI / 2.0).abs() < 1e-6);
}

#[test]
fn test_direction2_rotate() {
    let dir = Direction2::<f32>::x_axis();
    let rotated = dir.rotate(core::f32::consts::PI / 2.0);
    assert!((rotated.x()).abs() < 1e-6);
    assert!((rotated.y() - 1.0).abs() < 1e-6);
}

#[test]
fn test_direction2_perpendicular() {
    let dir = Direction2::<f32>::x_axis();
    let perp = dir.perpendicular();
    assert!((perp.dot(&dir)).abs() < 1e-6_f32);
}

#[test]
fn test_direction3_new() {
    let dir = Direction3::new(1.0_f32, 2.0, 2.0);
    assert!((dir.as_vec().length() - 1.0_f32).abs() < 1e-6_f32);
}

#[test]
fn test_direction3_axes() {
    let x = Direction3::<f32>::x_axis();
    assert_eq!(x.x(), 1.0);
    assert_eq!(x.y(), 0.0);
    assert_eq!(x.z(), 0.0);

    let y = Direction3::<f32>::y_axis();
    assert_eq!(y.x(), 0.0);
    assert_eq!(y.y(), 1.0);
    assert_eq!(y.z(), 0.0);

    let z = Direction3::<f32>::z_axis();
    assert_eq!(z.x(), 0.0);
    assert_eq!(z.y(), 0.0);
    assert_eq!(z.z(), 1.0);
}

#[test]
fn test_direction3_cross() {
    let dir1 = Direction3::<f32>::x_axis();
    let dir2 = Direction3::<f32>::y_axis();
    let cross = dir1.cross(&dir2);
    assert!((cross.x()).abs() < 1e-6);
    assert!((cross.y()).abs() < 1e-6);
    assert!((cross.z() - 1.0).abs() < 1e-6);
}

#[test]
fn test_direction3_angle() {
    let dir1 = Direction3::<f32>::x_axis();
    let dir2 = Direction3::<f32>::y_axis();
    let angle = dir1.angle(&dir2);
    assert!((angle - core::f32::consts::PI / 2.0).abs() < 1e-6);
}

#[test]
fn test_direction3_is_parallel() {
    let dir1 = Direction3::<f32>::x_axis();
    let dir2 = Direction3::<f32>::x_axis();
    assert!(dir1.is_parallel(&dir2, 1e-6));

    let dir3 = Direction3::<f32>::y_axis();
    assert!(!dir1.is_parallel(&dir3, 1e-6));
}

#[test]
fn test_direction3_is_perpendicular() {
    let dir1 = Direction3::<f32>::x_axis();
    let dir2 = Direction3::<f32>::y_axis();
    assert!(dir1.is_perpendicular(&dir2, 1e-6));

    let dir3 = Direction3::<f32>::x_axis();
    assert!(!dir1.is_perpendicular(&dir3, 1e-6));
}

#[test]
fn test_direction2_dot_self() {
    let dir = Direction2::<f32>::x_axis();
    assert_eq!(dir.dot(&dir), 1.0);
}

#[test]
fn test_direction2_dot_perpendicular() {
    let dir1 = Direction2::<f32>::x_axis();
    let dir2 = Direction2::<f32>::y_axis();
    assert_eq!(dir1.dot(&dir2), 0.0);
}

#[test]
fn test_direction2_angle_zero() {
    let dir = Direction2::<f32>::x_axis();
    assert_eq!(dir.angle(&dir), 0.0);
}

#[test]
fn test_direction2_rotate_full_circle() {
    let dir = Direction2::<f32>::x_axis();
    let rotated = dir.rotate(core::f32::consts::TAU);
    assert!((rotated.x() - dir.x()).abs() < 1e-6);
    assert!((rotated.y() - dir.y()).abs() < 1e-6);
}

#[test]
fn test_direction3_dot_self() {
    let dir = Direction3::<f32>::x_axis();
    assert_eq!(dir.dot(&dir), 1.0);
}

#[test]
fn test_direction3_dot_perpendicular() {
    let dir1 = Direction3::<f32>::x_axis();
    let dir2 = Direction3::<f32>::y_axis();
    assert_eq!(dir1.dot(&dir2), 0.0);
}

#[test]
fn test_direction3_angle_zero() {
    let dir = Direction3::<f32>::x_axis();
    assert_eq!(dir.angle(&dir), 0.0);
}

#[test]
fn test_direction3_cross_parallel() {
    let dir = Direction3::<f32>::x_axis();
    let cross = dir.cross(&dir);
    // 平行向量叉积为零向量，归一化后为 NaN
    assert!(cross.x().is_nan() || cross.x().abs() < 1e-6);
}
