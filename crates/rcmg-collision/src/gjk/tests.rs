//! 原有形状情形保留，并强化接触断言。

use super::*;
use rcmg_core::XYZ;
use rcmg_geometry::{AABB, Point3, Sphere};

#[test]
fn test_sphere_sphere_intersect() {
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);

    let sphere2 = Sphere::new(Point3::new(1.5, 0.0, 0.0), 1.0);

    assert!(intersects(&sphere1, &sphere2));
}

#[test]
fn test_sphere_sphere_no_intersect() {
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);

    let sphere2 = Sphere::new(Point3::new(3.0, 0.0, 0.0), 1.0);

    assert!(!intersects(&sphere1, &sphere2));
}

#[test]
fn test_box_box_intersect() {
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    let box2 = AABB::from_center_half_extents(XYZ::new(1.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    assert!(intersects(&box1, &box2));
}

#[test]
fn test_box_box_no_intersect() {
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    let box2 = AABB::from_center_half_extents(XYZ::new(3.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    assert!(!intersects(&box1, &box2));
}

#[test]
fn test_sphere_box_intersect() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.5);

    let box_ = AABB::from_center_half_extents(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.5, 0.5, 0.5));

    assert!(intersects(&sphere, &box_));
}

#[test]
fn test_sphere_support() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);

    let support = sphere.support(XYZ::new(1.0, 0.0, 0.0));
    assert!((support.x - 1.0).abs() < 1e-6);
}

#[test]
fn test_box_support() {
    let box_ = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

    let support = box_.support(XYZ::new(1.0, 1.0, 1.0));
    assert_eq!(support, XYZ::new(1.0, 1.0, 1.0));
}

// ===== 边界条件测试 =====

#[test]
fn test_sphere_touching() {
    // 两个球刚好接触（边界情况）
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let sphere2 = Sphere::new(Point3::new(2.0, 0.0, 0.0), 1.0);
    // 接触必须归为容差内，不能放宽为任意结果。

    assert!(intersects(&sphere1, &sphere2));
}

#[test]
fn test_sphere_barely_separated() {
    // 两个球几乎接触但分离
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let sphere2 = Sphere::new(Point3::new(2.001, 0.0, 0.0), 1.0);
    assert!(!intersects(&sphere1, &sphere2));
}

#[test]
fn test_zero_radius_sphere() {
    // 零半径球（退化情况）
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.0);
    let sphere2 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    assert!(intersects(&sphere1, &sphere2));
}

#[test]
fn test_tiny_sphere() {
    // 极小半径球（数值稳定性）
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1e-6);
    let sphere2 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    assert!(intersects(&sphere1, &sphere2));
}

#[test]
fn test_huge_sphere() {
    // 极大半径球（数值稳定性）
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1e6);
    let sphere2 = Sphere::new(Point3::new(1e5, 0.0, 0.0), 1.0);
    assert!(intersects(&sphere1, &sphere2));
}

#[test]
fn test_box_touching_face() {
    // 两个盒子面对面刚好接触
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(2.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(intersects(&box1, &box2));
}

#[test]
fn test_box_touching_edge() {
    // 两个盒子边对边刚好接触
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(2.0, 2.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    // 接触必须归为容差内，不能放宽为任意结果。

    assert!(intersects(&box1, &box2));
}

#[test]
fn test_box_touching_corner() {
    // 两个盒子角对角刚好接触
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(2.0, 2.0, 2.0), XYZ::new(1.0, 1.0, 1.0));
    // 接触必须归为容差内，不能放宽为任意结果。

    assert!(intersects(&box1, &box2));
}

#[test]
fn test_zero_volume_box() {
    // 零体积盒子（退化情况）
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(intersects(&box1, &box2));
}

#[test]
fn test_flat_box() {
    // 扁平盒子（一个维度为零）
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(0.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(intersects(&box1, &box2));
}

#[test]
fn test_line_box() {
    // 线状盒子（两个维度为零）
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(0.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(intersects(&box1, &box2));
}

#[test]
fn test_sphere_inside_box() {
    // 球完全在盒子内部
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.5);
    let box_ = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));
    assert!(intersects(&sphere, &box_));
}

#[test]
fn test_box_inside_sphere() {
    // 盒子完全在球内部
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 10.0);
    let box_ = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(intersects(&sphere, &box_));
}

#[test]
fn test_identical_spheres() {
    // 完全重合的球
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let sphere2 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    assert!(intersects(&sphere1, &sphere2));
}

#[test]
fn test_identical_boxes() {
    // 完全重合的盒子
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    assert!(intersects(&box1, &box2));
}

#[test]
fn test_sphere_far_away() {
    // 球距离非常远
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let sphere2 = Sphere::new(Point3::new(1e6, 0.0, 0.0), 1.0);
    assert!(!intersects(&sphere1, &sphere2));
}

#[test]
fn test_box_different_sizes() {
    // 不同大小的盒子相交
    let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    let box2 = AABB::from_center_half_extents(XYZ::new(1.5, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0));
    assert!(intersects(&box1, &box2));
}

#[test]
fn test_sphere_different_sizes() {
    // 不同大小的球相交
    let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let sphere2 = Sphere::new(Point3::new(2.5, 0.0, 0.0), 2.0);
    assert!(intersects(&sphere1, &sphere2));
}

#[test]
fn test_sphere_box_corner_case() {
    // 球与盒子角部相交
    let sphere = Sphere::new(Point3::new(2.0, 2.0, 2.0), 1.0);
    let box_ = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
    // 球心到盒子角的距离 = sqrt(3) ≈ 1.732
    // 球半径 = 1.0，应该不相交
    assert!(!intersects(&sphere, &box_));
}

#[test]
fn test_negative_direction_support() {
    // 测试负方向的支撑点
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
    let support = sphere.support(XYZ::new(-1.0, 0.0, 0.0));
    assert!((support.x + 1.0).abs() < 1e-6);
}

#[test]
fn test_diagonal_direction_support() {
    // 测试对角线方向的支撑点
    let box_ = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 2.0, 3.0));
    let support = box_.support(XYZ::new(1.0, 1.0, 1.0));
    assert_eq!(support, XYZ::new(1.0, 2.0, 3.0));
}

#[test]
fn test_mixed_sign_direction() {
    // 测试混合符号方向
    let box_ = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 2.0, 3.0));
    let support = box_.support(XYZ::new(1.0, -1.0, 1.0));
    assert_eq!(support, XYZ::new(1.0, -2.0, 3.0));
}

fn intersects<A: SupportFunction, B: SupportFunction>(a: &A, b: &B) -> bool {
    let report = GJK::query(a, b, GjkOptions::default()).unwrap();
    assert!(
        !matches!(report.status, GjkStatus::Unresolved(_)),
        "{report:?}"
    );
    report.status == GjkStatus::WithinTolerance
}
