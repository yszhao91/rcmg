use super::*;
use alloc::vec::Vec;
use approx::assert_relative_eq;
use rcmg_core::XYZ;
use rcmg_geometry::Plane;

#[test]
fn test_intersect_parallel_planes() {
    // 两个平行的平面
    let plane_a = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let plane_b = Plane::new(XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 0.0, 1.0));

    let result = intersect_planes::<f32>(&plane_a, &plane_b);
    assert!(result.is_none(), "平行平面不应该有交线");
}

#[test]
fn test_intersect_perpendicular_planes() {
    // 两个垂直的平面：XY 平面和 YZ 平面
    let plane_a = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let plane_b = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));

    let result = intersect_planes::<f32>(&plane_a, &plane_b);
    assert!(result.is_some(), "垂直平面应该有交线");

    let Some(IntersectionCurve::Line(line)) = result else {
        panic!("平面横截必须返回无限Line");
    };
    {
        // 交线应该沿 Y 轴方向
        let direction = line.direction;
        assert_relative_eq!(direction.x.abs(), 0.0, epsilon = 1e-5);
        assert_relative_eq!(direction.y.abs(), 1.0, epsilon = 1e-5);
        assert_relative_eq!(direction.z.abs(), 0.0, epsilon = 1e-5);
    }
}

#[test]
fn test_face_intersection_empty() {
    let intersection = FaceIntersection::<f32>::empty();
    assert!(intersection.is_empty());
    assert_eq!(intersection.curves.len(), 0);
    assert_eq!(intersection.points.len(), 0);
}

#[test]
fn test_intersect_plane_with_flat_surface() {
    // 测试平面与平坦曲面的交线
    // 曲面：z = 0 的平面（参数化为 (u, v) -> (u, v, 0)）
    let plane = Plane::new(XYZ::new(0.0, 0.0, 0.5), XYZ::new(0.0, 0.0, 1.0));

    let surface_eval = |u: f32, v: f32| XYZ::new(u, v, 0.0);

    let result = intersect_plane_surface(&plane, surface_eval, (0.0, 1.0), (0.0, 1.0), 10);

    assert!(result.is_ok());
    let intersection = result.unwrap();
    // 平面 z=0.5 与曲面 z=0 平行，不应该相交
    assert!(intersection.is_empty());
}

#[test]
fn test_intersect_plane_with_curved_surface() {
    // 测试平面与曲面的交线
    // 曲面：抛物面 z = x^2 + y^2
    // 平面：z = 0.25（应该与抛物面相交成圆）
    let plane = Plane::new(XYZ::new(0.0, 0.0, 0.25), XYZ::new(0.0, 0.0, 1.0));

    let surface_eval = |u: f32, v: f32| {
        // 参数化：u, v ∈ [-1, 1]
        let x = u * 2.0 - 1.0; // 映射到 [-1, 1]
        let y = v * 2.0 - 1.0; // 映射到 [-1, 1]
        XYZ::new(x, y, x * x + y * y)
    };

    let result = intersect_plane_surface(
        &plane,
        surface_eval,
        (0.0, 1.0),
        (0.0, 1.0),
        30, // 增加分辨率
    );

    assert!(result.is_ok());
    let intersection = result.unwrap();

    // 调试输出
    if intersection.is_empty() {
        // 手动检查几个点
        let p1 = surface_eval(0.5, 0.5);
        let p2 = surface_eval(0.3, 0.3);
        println!("p1 = {:?}, dist = {}", p1, plane.distance_to_point(p1));
        println!("p2 = {:?}, dist = {}", p2, plane.distance_to_point(p2));
    }

    // 应该有交线（圆形）
    assert!(!intersection.is_empty(), "抛物面与平面应该相交");

    if !intersection.curves.is_empty() {
        match &intersection.curves[0] {
            IntersectionCurve::Polyline(points) => {
                // 应该有多个交点
                assert!(points.len() > 5, "交线应该有多个采样点");

                // 所有点应该接近平面 z = 0.25
                for point in points {
                    assert_relative_eq!(point.z, 0.25, epsilon = 0.15);
                }
            }
            _ => panic!("期望得到折线"),
        }
    }
}

#[test]
fn test_intersect_plane_with_sphere() {
    // 测试平面与球面的交线（应该是圆）
    // 球面：x^2 + y^2 + z^2 = 1
    let plane = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));

    let surface_eval = |u: f32, v: f32| {
        // 球面参数化：u ∈ [0, 2π], v ∈ [0, π]
        let theta = u * 2.0 * core::f32::consts::PI;
        let phi = v * core::f32::consts::PI;
        XYZ::new(phi.sin() * theta.cos(), phi.sin() * theta.sin(), phi.cos())
    };

    let result = intersect_plane_surface(&plane, surface_eval, (0.0, 1.0), (0.0, 1.0), 30);

    assert!(result.is_ok());
    let intersection = result.unwrap();
    // 平面 z=0 与单位球面相交，应该得到单位圆
    assert!(!intersection.is_empty());

    if !intersection.curves.is_empty() {
        match &intersection.curves[0] {
            IntersectionCurve::Polyline(points) => {
                assert!(points.len() > 10, "圆应该有足够多的采样点");

                // 所有点应该在平面 z ≈ 0 上
                for point in points {
                    assert_relative_eq!(point.z, 0.0, epsilon = 0.15);
                    // 所有点到原点的距离应该接近 1（单位圆）
                    let radius = (point.x * point.x + point.y * point.y).sqrt();
                    assert_relative_eq!(radius, 1.0, epsilon = 0.2);
                }
            }
            _ => panic!("期望得到折线"),
        }
    }
}

#[test]
fn test_face_intersection_with_curves() {
    let curve = IntersectionCurve::LineSegment {
        start: XYZ::new(0.0, 0.0, 0.0),
        end: XYZ::new(1.0, 1.0, 1.0),
    };
    let intersection = FaceIntersection {
        curves: alloc::vec![curve],
        points: Vec::new(),
    };
    assert!(!intersection.is_empty());
    assert_eq!(intersection.curves.len(), 1);
}

#[test]
fn test_face_intersection_with_points() {
    let intersection = FaceIntersection {
        curves: Vec::new(),
        points: alloc::vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0)],
    };
    assert!(!intersection.is_empty());
    assert_eq!(intersection.points.len(), 2);
}

#[test]
fn test_intersect_planes_coincident() {
    let plane_a = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let plane_b = Plane::new(XYZ::new(1.0, 1.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let result = intersect_planes::<f32>(&plane_a, &plane_b);
    assert!(result.is_none(), "重合平面不应该有交线");
}

#[test]
fn test_intersect_planes_at_angle() {
    let plane_a = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0));
    let plane_b = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 1.0, 0.0));
    let result = intersect_planes::<f32>(&plane_a, &plane_b);
    assert!(result.is_some());
    let Some(IntersectionCurve::Line(line)) = result else {
        panic!("平面横截必须返回无限Line");
    };
    {
        let direction = line.direction;
        assert_relative_eq!(direction.z.abs(), 1.0, epsilon = 1e-5);
    }
}

#[test]
fn test_intersect_plane_surface_minimal_resolution() {
    let plane = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let surface_eval = |u: f32, v: f32| XYZ::new(u, v, 0.0);
    let result = intersect_plane_surface(&plane, surface_eval, (0.0, 1.0), (0.0, 1.0), 2);
    assert!(result.is_ok());
}

#[test]
fn test_intersect_plane_surface_zero_range() {
    let plane = Plane::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 1.0));
    let surface_eval = |u: f32, v: f32| XYZ::new(u, v, u * u + v * v);
    let result = intersect_plane_surface(&plane, surface_eval, (0.5, 0.5), (0.5, 0.5), 10);
    assert!(result.is_ok());
    let intersection = result.unwrap();
    assert!(intersection.is_empty());
}

#[test]
fn test_intersection_curve_line_segment() {
    let curve = IntersectionCurve::LineSegment {
        start: XYZ::new(0.0, 0.0, 0.0),
        end: XYZ::new(1.0, 0.0, 0.0),
    };
    match curve {
        IntersectionCurve::LineSegment { start, end } => {
            assert_eq!(start, XYZ::new(0.0, 0.0, 0.0));
            assert_eq!(end, XYZ::new(1.0, 0.0, 0.0));
        }
        _ => panic!("期望得到线段"),
    }
}

#[test]
fn test_intersection_curve_polyline() {
    let points = alloc::vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.5, 0.5, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
    ];
    let curve = IntersectionCurve::Polyline(points.clone());
    match curve {
        IntersectionCurve::Polyline(pts) => {
            assert_eq!(pts.len(), 3);
            assert_eq!(pts[0], points[0]);
        }
        _ => panic!("期望得到折线"),
    }
}
