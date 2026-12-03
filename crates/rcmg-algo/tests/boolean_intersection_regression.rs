//! 布尔求交审计红灯：非网格交线和错误输入不能被正常空结果掩盖。
use rcmg_algo::boolean::{IntersectionCurve, intersect_faces, intersect_surfaces};
use rcmg_core::XYZ;
use rcmg_geometry::Plane;
use std::cell::Cell;

#[test]
fn transverse_infinite_planes_are_not_disjoint_faces() {
    let x = Plane::new(XYZ::new(3.0_f64, 0.0, 0.0), XYZ::X);
    let z = Plane::new(XYZ::new(0.0_f64, 0.0, 4.0), XYZ::Z);
    let result = intersect_faces(&x, &z).unwrap();
    assert!(
        !result.is_empty(),
        "x=3 与 z=4 的交集是无限直线，不能报告无交"
    );
}

#[test]
fn transverse_parametric_planes_intersect_between_sample_rows() {
    let result = intersect_surfaces(
        |u: f64, v: f64| XYZ::new(3.0, 2.0 * u, 4.0 * v),
        (0.0, 1.0, 0.0, 1.0),
        |u: f64, v: f64| XYZ::new(4.0 * u, 0.371, 4.0 * v),
        (0.0, 1.0, 0.0, 1.0),
        8,
        1e-8,
    )
    .unwrap();
    assert!(
        !result.curves.is_empty(),
        "合法横截交线不能依赖两张采样网格恰好重合"
    );
    for curve in result.curves {
        let points = match curve {
            IntersectionCurve::Polyline(points) => points,
            IntersectionCurve::LineSegment { start, end } => vec![start, end],
            IntersectionCurve::Line(_) => panic!("有限参数域的交线不能返回无限Line"),
        };
        assert!(points.len() >= 2);
        for point in points {
            assert!((point.x - 3.0).abs() < 1e-8);
            assert!((point.y - 0.371).abs() < 1e-8);
            assert!(point.z >= -1e-8 && point.z <= 4.0 + 1e-8);
        }
    }
}

#[test]
fn invalid_tolerance_is_not_reported_as_no_intersection() {
    let calls = Cell::new(0usize);
    let surface = |u: f64, v: f64| {
        calls.set(calls.get() + 1);
        XYZ::new(u, v, 0.0)
    };
    for tolerance in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        assert!(
            intersect_surfaces(
                surface,
                (0.0, 1.0, 0.0, 1.0),
                surface,
                (0.0, 1.0, 0.0, 1.0),
                3,
                tolerance
            )
            .is_err()
        );
    }
    assert_eq!(calls.get(), 0, "无效参数应在任何几何求值之前拒绝");
}
