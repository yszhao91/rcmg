//! 求交与最近点接口回归。

use super::*;
use crate::{Ray, Vec3};

#[test]
fn test_ray_triangle_intersection() {
    let ray = Ray::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
    let v0 = Vec3::new(-1.0, -1.0, 0.0);
    let v1 = Vec3::new(1.0, -1.0, 0.0);
    let v2 = Vec3::new(0.0, 1.0, 0.0);

    let result = ray_triangle_intersection(&ray, v0, v1, v2);
    assert!(result.is_some());
    assert!((result.unwrap() - 1.0).abs() < 1e-5);
}

#[test]
fn test_ray_triangle_miss() {
    let ray = Ray::new(Vec3::new(5.0, 5.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
    let v0 = Vec3::new(-1.0, -1.0, 0.0);
    let v1 = Vec3::new(1.0, -1.0, 0.0);
    let v2 = Vec3::new(0.0, 1.0, 0.0);

    let result = ray_triangle_intersection(&ray, v0, v1, v2);
    assert!(result.is_none());
}

#[test]
fn test_ray_cylinder_intersection() {
    let ray = Ray::new(Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
    let base = Vec3::new(0.0, 0.0, 0.0);
    let axis = Vec3::new(0.0, 1.0, 0.0);

    let result = ray_cylinder_intersection(&ray, base, axis, 0.5, 2.0);
    assert!(result.is_some());
}

#[test]
fn test_ray_ellipsoid_intersection() {
    let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 1.0));
    let center = Vec3::new(0.0, 0.0, 0.0);
    let radii = Vec3::new(1.0, 2.0, 1.0);

    let result = ray_ellipsoid_intersection(&ray, center, radii);
    assert!(result.is_some());
}

#[test]
fn test_segment_segment_closest_points() {
    let a0 = Vec3::new(0.0, 0.0, 0.0);
    let a1 = Vec3::new(1.0, 0.0, 0.0);
    let b0 = Vec3::new(0.5, 1.0, 0.0);
    let b1 = Vec3::new(0.5, -1.0, 0.0);

    let (p1, p2, dist) = segment_segment_closest_points(a0, a1, b0, b1);

    assert!((p1.x - 0.5).abs() < 1e-5);
    assert!((p2.x - 0.5).abs() < 1e-5);
    assert!((dist - 0.0).abs() < 1e-5);
}
