//! 独立解析形状与二进制变换；不复写被测最近点/距离算法。
use rcmg_core::{Vec3, XY, XYZ};
use rcmg_geometry::{Capsule, Cone, Cylinder, Point3, Polygon2, Sphere, Triangle3};
use rcmg_geometry::{distance, projection};

fn near(actual: f32, expected: f32, tolerance: f32) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= tolerance,
        "actual={actual}, expected={expected}, tolerance={tolerance}"
    );
}

fn point_near(actual: XYZ<f32>, expected: XYZ<f32>, tolerance: f32) {
    near(actual.x, expected.x, tolerance);
    near(actual.y, expected.y, tolerance);
    near(actual.z, expected.z, tolerance);
}

// 坐标循环置换是正交旋转，不经被测矩阵或归一化算法。
fn rotate(p: XYZ<f32>, turns: usize) -> XYZ<f32> {
    match turns % 3 {
        0 => p,
        1 => XYZ::new(p.z, p.x, p.y),
        _ => XYZ::new(p.y, p.z, p.x),
    }
}

#[test]
fn segment_distance_preserves_binary_scale_translation_and_axis_rotation() {
    for power in [-40, -20, 0, 20, 40] {
        let s = 2.0_f32.powi(power);
        for turns in 0..3 {
            let a = rotate(XYZ::new(8.0, -4.0, 2.0) * s, turns);
            let b = a + rotate(XYZ::new(2.0, 0.0, 0.0) * s, turns);
            let p = a + rotate(XYZ::new(1.0, 3.0, 0.0) * s, turns);
            near(distance::point_to_segment(b, a, b), 0.0, s * 1e-6);
            near(distance::point_to_segment(p, a, b), 3.0 * s, s * 1e-5);
        }
        let a = XY::new(8.0 * s, -4.0 * s);
        let b = XY::new(10.0 * s, -4.0 * s);
        let p = XY::new(9.0 * s, -s);
        near(distance::point_to_segment_2d(b, a, b), 0.0, s * 1e-6);
        near(distance::point_to_segment_2d(p, a, b), 3.0 * s, s * 1e-5);
    }
}

#[test]
fn zero_segments_and_degenerate_triangles_reduce_to_their_actual_sets() {
    let a = XYZ::new(2.0, 3.0, 4.0);
    let p = a + XYZ::new(0.0, 3.0, 4.0);
    near(distance::point_to_segment(p, a, a), 5.0, 1e-6);
    near(
        distance::point_to_segment_2d(XY::new(5.0, 7.0), XY::new(2.0, 3.0), XY::new(2.0, 3.0)),
        5.0,
        1e-6,
    );
    for points in [
        [a, a, a],
        [a, a + XYZ::new(1.0, 0.0, 0.0), a + XYZ::new(2.0, 0.0, 0.0)],
    ] {
        let tri = Triangle3::new(
            Point3::from_xyz(points[0]),
            Point3::from_xyz(points[1]),
            Point3::from_xyz(points[2]),
        );
        near(distance::point_to_triangle(p, &tri), 5.0, 1e-6);
        point_near(projection::project_point_to_triangle(p, &tri), a, 1e-6);
    }
}

#[test]
fn triangle_projection_preserves_scale_translation_and_axis_rotation() {
    for power in [-40, -20, 0, 20, 40] {
        let s = 2.0_f32.powi(power);
        for turns in 0..3 {
            let a = rotate(XYZ::new(8.0, -4.0, 2.0) * s, turns);
            let b = a + rotate(XYZ::new(4.0, 0.0, 0.0) * s, turns);
            let c = a + rotate(XYZ::new(0.0, 4.0, 0.0) * s, turns);
            let tri = Triangle3::new(
                Point3::from_xyz(a),
                Point3::from_xyz(b),
                Point3::from_xyz(c),
            );
            let on_face = a + rotate(XYZ::new(1.0, 1.0, 0.0) * s, turns);
            let above = on_face + rotate(XYZ::new(0.0, 0.0, 2.0) * s, turns);
            near(distance::point_to_triangle(on_face, &tri), 0.0, s * 1e-6);
            near(distance::point_to_triangle(above, &tri), 2.0 * s, s * 1e-5);
            point_near(
                projection::project_point_to_triangle(above, &tri),
                on_face,
                s * 1e-5,
            );
        }
    }
}

#[test]
fn finite_cylinder_projects_to_nearest_cap_side_and_rim_under_transform() {
    for s in [2.0_f32.powi(-16), 1.0, 65536.0] {
        for turns in 0..3 {
            let base = rotate(XYZ::new(8.0, -4.0, 2.0) * s, turns);
            let axis = rotate(XYZ::new(0.0, 1.0, 0.0), turns);
            let cylinder = Cylinder::new(
                Point3::from_xyz(base),
                Vec3::new(axis.x, axis.y, axis.z),
                s,
                2.0 * s,
            );
            // 每项列出解析最近点与距离；内点距离遵循闭合表面合同。
            let cases = [
                (
                    XYZ::new(2.0, 3.0, 0.0),
                    XYZ::new(1.0, 2.0, 0.0),
                    2.0_f32.sqrt(),
                ),
                (XYZ::new(0.0, 3.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 1.0),
                (XYZ::new(0.5, -1.0, 0.0), XYZ::new(0.5, 0.0, 0.0), 1.0),
                (XYZ::new(0.5, 0.25, 0.0), XYZ::new(0.5, 0.0, 0.0), 0.25),
                (XYZ::new(0.75, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0), 0.25),
            ];
            for (p, expected, d) in cases {
                let p = base + rotate(p * s, turns);
                let expected = base + rotate(expected * s, turns);
                point_near(
                    projection::project_point_to_cylinder(p, &cylinder),
                    expected,
                    s * 1e-5,
                );
                let nearest = cylinder.closest_point(&Point3::from_xyz(p));
                point_near(
                    XYZ::new(nearest.x(), nearest.y(), nearest.z()),
                    expected,
                    s * 1e-5,
                );
                near(distance::point_to_cylinder(p, &cylinder), d * s, s * 1e-5);
            }
        }
    }
}

#[test]
fn cone_distance_uses_closed_boundary_and_preserves_scale_translation() {
    for s in [2.0_f32.powi(-16), 1.0, 65536.0] {
        let base = XYZ::new(8.0, -4.0, 2.0) * s;
        let cone = Cone::new(base, s, s);
        for (p, expected) in [
            (XYZ::new(1.0, 0.5, 0.0), 0.5 / 2.0_f32.sqrt()),
            (XYZ::new(0.0, 2.0, 0.0), 1.0),
            (XYZ::new(0.5, -1.0, 0.0), 1.0),
            (XYZ::new(0.0, 0.25, 0.0), 0.25),
            (XYZ::new(0.0, 0.75, 0.0), 0.25 / 2.0_f32.sqrt()),
        ] {
            near(
                distance::point_to_cone(base + p * s, &cone),
                expected * s,
                s * 1e-5,
            );
        }
    }
}

#[test]
fn nonunique_sphere_and_capsule_points_are_valid_without_fixed_direction() {
    let center = XYZ::new(8.0, -4.0, 2.0);
    for radius in [0.25, 2.0, 8.0] {
        let sphere = Sphere::new(Point3::from_xyz(center), radius);
        let p = projection::project_point_to_sphere(center, &sphere);
        near((p - center).length(), radius, radius * 1e-5);
    }
    for direction in [
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        XYZ::new(2.0, 2.0, 1.0),
    ] {
        let end = center + direction * 4.0;
        let capsule = Capsule::new(center, end, 1.0);
        let middle = center + direction * 2.0;
        let p = capsule.closest_point_on_surface(middle);
        // 中点最近球面是一圈：径向长度为1且垂直轴，不约束任选方向。
        near((p - middle).length(), 1.0, 1e-5);
        near((p - middle).dot(direction), 0.0, 1e-5);
    }
    let sphere = Sphere::new(Point3::from_xyz(center), 0.0);
    point_near(
        projection::project_point_to_sphere(center, &sphere),
        center,
        0.0,
    );
    let capsule = Capsule::new(center, center, 2.0);
    near(
        (capsule.closest_point_on_surface(center) - center).length(),
        2.0,
        1e-5,
    );
}

#[test]
fn line_projection_accepts_scaled_direction_and_zero_direction_is_origin() {
    let origin = XYZ::new(8.0, -4.0, 2.0);
    let p = origin + XYZ::new(1.0, 3.0, 0.0);
    for factor in [-65536.0, -1.0, 2.0_f32.powi(-40), 1.0, 65536.0] {
        point_near(
            projection::project_point_to_line(p, origin, XYZ::new(factor, 0.0, 0.0)),
            origin + XYZ::new(1.0, 0.0, 0.0),
            1e-5,
        );
    }
    point_near(
        projection::project_point_to_line(p, origin, XYZ::ZERO),
        origin,
        0.0,
    );
}

#[test]
fn polygon_area_and_concavity_preserve_binary_transform_and_winding() {
    for s in [2.0_f32.powi(-20), 1.0, 65536.0] {
        for offset in [XY::new(0.0, 0.0), XY::new(65536.0, -65536.0)] {
            // 平移也乘以尺度，所有输入特征仍可精确表示为f32。
            let mut points: Vec<_> = [
                XY::new(0.0, 0.0),
                XY::new(2.0, 0.0),
                XY::new(1.0, 0.5),
                XY::new(2.0, 2.0),
                XY::new(0.0, 2.0),
            ]
            .into_iter()
            .map(|p| (p + offset) * s)
            .collect();
            for _ in 0..2 {
                let polygon = Polygon2::new(points.clone());
                // 2×2方形去掉右侧底2、高1的三角形，面积为3。
                near(polygon.area(), 3.0 * s * s, s * s * 1e-5);
                assert!(!polygon.is_convex());
                points.reverse();
            }
        }
    }
}

#[test]
fn cylinder_distance_does_not_round_away_radius_before_measuring() {
    // 输入中心、轴上查询点和半径均精确可表示；最近表面点未必能以f32世界坐标表示。
    // 距离仍须在原宽计算域内测完，不能从已经舍入回轴上的输出点反推。
    let large = 2.0_f32.powi(25);
    let cylinder = Cylinder::new(
        Point3::new(large, 0.0, large),
        Vec3::new(0.0, 1.0, 0.0),
        1.0,
        4.0,
    );
    near(
        distance::point_to_cylinder(XYZ::new(large, 2.0, large), &cylinder),
        1.0,
        1e-6,
    );
}
