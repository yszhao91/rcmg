use super::*;
use alloc::vec;
use approx::assert_relative_eq;

#[test]
fn test_intersect_two_spheres() {
    // 测试两个球面的交线（应该是圆）
    // 球面1：中心 (0, 0, 0)，半径 1
    // 球面2：中心 (1, 0, 0)，半径 1
    let surface1 = |u: f32, v: f32| {
        let theta = u * 2.0 * core::f32::consts::PI;
        let phi = v * core::f32::consts::PI;
        XYZ::new(phi.sin() * theta.cos(), phi.sin() * theta.sin(), phi.cos())
    };

    let surface2 = |u: f32, v: f32| {
        let theta = u * 2.0 * core::f32::consts::PI;
        let phi = v * core::f32::consts::PI;
        XYZ::new(
            1.0 + phi.sin() * theta.cos(),
            phi.sin() * theta.sin(),
            phi.cos(),
        )
    };

    let result = intersect_surfaces(
        surface1,
        (0.0, 1.0, 0.0, 1.0),
        surface2,
        (0.0, 1.0, 0.0, 1.0),
        15,
        0.15,
    );

    assert!(result.is_ok());
    let intersection = result.unwrap();
    assert!(!intersection.curves.is_empty() || !intersection.points.is_empty());

    // 交线应该在平面 x = 0.5 附近
    if let Some(IntersectionCurve::Polyline(points)) = intersection.curves.first() {
        assert!(points.len() > 5, "交线应该有足够多的点");
        for point in points {
            assert_relative_eq!(point.x, 0.5, epsilon = 0.3);
        }
    }
}

#[test]
fn test_intersect_sphere_and_plane_surface() {
    // 测试球面与平面的交线
    let sphere = |u: f32, v: f32| {
        let theta = u * 2.0 * core::f32::consts::PI;
        let phi = v * core::f32::consts::PI;
        XYZ::new(phi.sin() * theta.cos(), phi.sin() * theta.sin(), phi.cos())
    };

    let plane = |u: f32, v: f32| XYZ::new(u * 2.0 - 1.0, v * 2.0 - 1.0, 0.0);

    let result = intersect_surfaces(
        sphere,
        (0.0, 1.0, 0.0, 1.0),
        plane,
        (0.0, 1.0, 0.0, 1.0),
        20,
        0.1,
    );

    assert!(result.is_ok());
    let intersection = result.unwrap();
    assert!(!intersection.curves.is_empty() || !intersection.points.is_empty());

    // 所有交点应该在 z ≈ 0 平面上
    let all_points: Vec<_> = if !intersection.curves.is_empty() {
        match &intersection.curves[0] {
            IntersectionCurve::Polyline(points) => points.clone(),
            _ => Vec::new(),
        }
    } else {
        intersection.points.clone()
    };

    for point in all_points {
        assert_relative_eq!(point.z, 0.0, epsilon = 0.15);
    }
}

#[test]
fn test_no_intersection() {
    // 测试两个不相交的平面
    let plane1 = |u: f32, v: f32| XYZ::new(u, v, 0.0);
    let plane2 = |u: f32, v: f32| XYZ::new(u, v, 2.0);

    let result = intersect_surfaces(
        plane1,
        (0.0, 1.0, 0.0, 1.0),
        plane2,
        (0.0, 1.0, 0.0, 1.0),
        10,
        0.1,
    );

    assert!(result.is_err(), "有限采样不能证明两个闭包全域无交");
}

#[test]
fn test_intersect_surfaces_min_resolution() {
    let plane1 = |u: f32, v: f32| XYZ::new(u, v, 0.0);
    let plane2 = |u: f32, v: f32| XYZ::new(u, v, 0.0);

    let result = intersect_surfaces(
        plane1,
        (0.0, 1.0, 0.0, 1.0),
        plane2,
        (0.0, 1.0, 0.0, 1.0),
        2,
        0.1,
    );

    assert!(result.is_err(), "重合/欠秩及无效域不能伪装成正则交线成功");
}

#[test]
fn test_intersect_surfaces_invalid_resolution() {
    let plane1 = |u: f32, v: f32| XYZ::new(u, v, 0.0);
    let plane2 = |u: f32, v: f32| XYZ::new(u, v, 0.0);

    let result = intersect_surfaces(
        plane1,
        (0.0, 1.0, 0.0, 1.0),
        plane2,
        (0.0, 1.0, 0.0, 1.0),
        1,
        0.1,
    );

    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "分辨率必须至少为 2");
}

#[test]
fn test_intersect_identical_surfaces() {
    let plane = |u: f32, v: f32| XYZ::new(u, v, 0.0);

    let result = intersect_surfaces(
        plane,
        (0.0, 1.0, 0.0, 1.0),
        plane,
        (0.0, 1.0, 0.0, 1.0),
        5,
        0.1,
    );

    assert!(result.is_err(), "重合/欠秩及无效域不能伪装成正则交线成功");
}

#[test]
fn test_intersect_surfaces_large_tolerance() {
    let plane1 = |u: f32, v: f32| XYZ::new(u, v, 0.0);
    let plane2 = |u: f32, v: f32| XYZ::new(u, v, 0.5);

    let result = intersect_surfaces(
        plane1,
        (0.0, 1.0, 0.0, 1.0),
        plane2,
        (0.0, 1.0, 0.0, 1.0),
        5,
        1.0,
    );

    assert!(result.is_err(), "重合/欠秩及无效域不能伪装成正则交线成功");
}

#[test]
fn test_intersect_surfaces_zero_domain() {
    let plane1 = |u: f32, v: f32| XYZ::new(u, v, 0.0);
    let plane2 = |u: f32, v: f32| XYZ::new(u, v, 0.0);

    let result = intersect_surfaces(
        plane1,
        (0.0, 0.0, 0.0, 0.0),
        plane2,
        (0.0, 1.0, 0.0, 1.0),
        5,
        0.1,
    );

    assert!(result.is_err(), "重合/欠秩及无效域不能伪装成正则交线成功");
}

#[test]
fn test_surface_surface_intersection_clone() {
    let intersection = SurfaceSurfaceIntersection {
        curves: vec![IntersectionCurve::Polyline(vec![XYZ::new(0.0, 0.0, 0.0)])],
        points: vec![XYZ::new(1.0, 1.0, 1.0)],
    };

    let cloned = intersection.clone();
    assert_eq!(cloned.curves.len(), 1);
    assert_eq!(cloned.points.len(), 1);
}

#[test]
fn test_surface_surface_intersection_debug() {
    let intersection = SurfaceSurfaceIntersection {
        curves: Vec::new(),
        points: vec![XYZ::new(0.0, 0.0, 0.0)],
    };

    let debug_str = format!("{:?}", intersection);
    assert!(debug_str.contains("SurfaceSurfaceIntersection"));
}
