use super::*;
use crate::bezier::CubicBezier;
use rcmg_core::XYZ;

#[test]
fn test_curve_curve_intersection() {
    // 两条相交的三次 Bezier 曲线
    let c1 = CubicBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let c2 = CubicBezier::new(
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(3.0, 1.0, 0.0),
    );

    let report = curve_curve_intersection(&c1, &c2, 1e-3).unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    let intersections = report.intersections;

    // 应该至少找到一个交点
    assert!(!intersections.is_empty());

    // 验证交点在两条曲线上
    for intersection in &intersections {
        let p1 = c1.evaluate(intersection.t1);
        let p2 = c2.evaluate(intersection.t2.unwrap());
        let dist = (p1 - p2).length();
        assert!(dist < 0.01);
    }
}

#[test]
fn test_curve_plane_intersection() {
    let curve = CubicBezier::new(
        XYZ::new(0.0, -1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, -1.0, 0.0),
    );

    // y = 0 平面
    let plane_origin = XYZ::new(0.0, 0.0, 0.0);
    let plane_normal = XYZ::new(0.0, 1.0, 0.0);

    let report = curve_plane_intersection(
        &curve,
        &rcmg_geometry::Plane {
            origin: plane_origin,
            normal: plane_normal,
        },
        1e-3,
    )
    .unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    assert_eq!(report.intersections.len(), 2);
    for intersection in report.intersections {
        assert!(intersection.point.y.abs() <= 1e-3);
    }
}

#[test]
fn test_curve_self_intersection() {
    // 创建一个自相交的曲线（8字形）
    let curve = CubicBezier::new(
        XYZ::new(0.0_f32, 0.0, 0.0),
        XYZ::new(2.0, 2.0, 0.0),
        XYZ::new(2.0, -2.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
    );

    let report = curve_self_intersection(&curve, 1e-3_f32).unwrap();
    assert!(!report.is_complete_within_tolerance());
    let intersections = report.intersections;

    // 8字形曲线应该有自相交点
    // 注意：起点和终点重合不算自相交
    assert!(!intersections.is_empty());
}
