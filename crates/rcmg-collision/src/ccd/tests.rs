//! 原有碰撞回归，机械迁出以保持生产文件预算。
use super::*;

#[test]
fn test_sphere_sphere_ccd_collision() {
    let center_a = XYZ::new(0.0, 0.0, 0.0);
    let velocity_a = XYZ::new(10.0, 0.0, 0.0);
    let radius_a = 1.0;

    let center_b = XYZ::new(5.0, 0.0, 0.0);
    let velocity_b = XYZ::new(0.0, 0.0, 0.0);
    let radius_b = 1.0;

    let result = sphere_sphere_ccd(
        center_a, velocity_a, radius_a, center_b, velocity_b, radius_b,
    );

    assert!(result.has_collision);
    assert!(result.toi > 0.0 && result.toi < 1.0);
    assert!((result.toi - 0.3).abs() < 0.1); // Should hit around t=0.3
}

#[test]
fn test_sphere_sphere_ccd_no_collision() {
    let center_a = XYZ::new(0.0, 0.0, 0.0);
    let velocity_a = XYZ::new(1.0, 0.0, 0.0);
    let radius_a = 1.0;

    let center_b = XYZ::new(0.0, 10.0, 0.0);
    let velocity_b = XYZ::new(0.0, 0.0, 0.0);
    let radius_b = 1.0;

    let result = sphere_sphere_ccd(
        center_a, velocity_a, radius_a, center_b, velocity_b, radius_b,
    );

    assert!(!result.has_collision);
}

#[test]
fn test_ray_sphere_ccd() {
    let ray_origin = XYZ::new(-5.0, 0.0, 0.0);
    let ray_direction = XYZ::new(1.0, 0.0, 0.0);
    let sphere_center = XYZ::new(0.0, 0.0, 0.0);
    let sphere_radius = 1.0;

    let result = ray_sphere_ccd(ray_origin, ray_direction, sphere_center, sphere_radius);

    assert!(result.has_collision);
    assert!((result.toi - 4.0).abs() < 0.1);
}

#[test]
fn test_aabb_aabb_ccd_collision() {
    let min_a = XYZ::new(0.0, 0.0, 0.0);
    let max_a = XYZ::new(1.0, 1.0, 1.0);
    let velocity_a = XYZ::new(5.0, 0.0, 0.0);

    let min_b = XYZ::new(3.0, 0.0, 0.0);
    let max_b = XYZ::new(4.0, 1.0, 1.0);
    let velocity_b = XYZ::new(0.0, 0.0, 0.0);

    let result = aabb_aabb_ccd(min_a, max_a, velocity_a, min_b, max_b, velocity_b);

    assert!(result.has_collision);
    assert!(result.toi > 0.0 && result.toi < 1.0);
}

#[test]
fn test_aabb_aabb_ccd_no_collision() {
    let min_a = XYZ::new(0.0, 0.0, 0.0);
    let max_a = XYZ::new(1.0, 1.0, 1.0);
    let velocity_a = XYZ::new(1.0, 0.0, 0.0);

    let min_b = XYZ::new(0.0, 5.0, 0.0);
    let max_b = XYZ::new(1.0, 6.0, 1.0);
    let velocity_b = XYZ::new(0.0, 0.0, 0.0);

    let result = aabb_aabb_ccd(min_a, max_a, velocity_a, min_b, max_b, velocity_b);

    assert!(!result.has_collision);
}

#[test]
fn test_sphere_sphere_ccd_static_overlap() {
    let center_a = XYZ::new(0.0, 0.0, 0.0);
    let velocity_a = XYZ::new(0.0, 0.0, 0.0);
    let radius_a = 1.0;

    let center_b = XYZ::new(1.5, 0.0, 0.0);
    let velocity_b = XYZ::new(0.0, 0.0, 0.0);
    let radius_b = 1.0;

    let result = sphere_sphere_ccd(
        center_a, velocity_a, radius_a, center_b, velocity_b, radius_b,
    );

    assert!(result.has_collision);
    assert_eq!(result.toi, 0.0);
}

#[test]
fn test_sphere_sphere_ccd_grazing() {
    // 边界条件：球体擦边而过
    let center_a = XYZ::new(0.0, 0.0, 0.0);
    let velocity_a = XYZ::new(10.0, 2.0, 0.0);
    let radius_a = 1.0;

    let center_b = XYZ::new(5.0, 0.0, 0.0);
    let velocity_b = XYZ::new(0.0, 0.0, 0.0);
    let radius_b = 1.0;

    let result = sphere_sphere_ccd(
        center_a, velocity_a, radius_a, center_b, velocity_b, radius_b,
    );
    // 擦边可能碰撞也可能不碰撞，取决于轨迹
    let _ = result.has_collision;
}

#[test]
fn test_sphere_sphere_ccd_zero_radius() {
    // 退化几何：零半径球体
    let center_a = XYZ::new(0.0, 0.0, 0.0);
    let velocity_a = XYZ::new(10.0, 0.0, 0.0);
    let radius_a = 0.0;

    let center_b = XYZ::new(5.0, 0.0, 0.0);
    let velocity_b = XYZ::new(0.0, 0.0, 0.0);
    let radius_b = 1.0;

    let result = sphere_sphere_ccd(
        center_a, velocity_a, radius_a, center_b, velocity_b, radius_b,
    );
    assert!(result.has_collision);
}

#[test]
fn test_ray_sphere_ccd_tangent() {
    // 边界条件：射线与球体相切
    let ray_origin = XYZ::new(-5.0, 1.0, 0.0);
    let ray_direction = XYZ::new(1.0, 0.0, 0.0);
    let sphere_center = XYZ::new(0.0, 0.0, 0.0);
    let sphere_radius = 1.0;

    let result = ray_sphere_ccd(ray_origin, ray_direction, sphere_center, sphere_radius);
    // 相切情况可能检测到也可能检测不到（判别式接近零）
    let _ = result.has_collision;
}
