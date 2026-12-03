use super::intersection::segments_intersect;
use alloc::vec;

use super::*;
use crate::bezier::CubicBezier;

#[test]
fn test_offset_curve_2d() {
    let curve = CubicBezier::new(
        XYZ::new(0.0_f32, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let plane_normal = XYZ::new(0.0_f32, 0.0, 1.0);
    let offset = offset_curve_2d(&curve, 0.5_f32, plane_normal, 1e-3_f32);

    assert!(!offset.points.is_empty());
    assert_eq!(offset.points.len(), offset.parameters.len());
}

#[test]
fn test_offset_curve_3d() {
    let curve = CubicBezier::new(
        XYZ::new(0.0_f32, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 1.0),
        XYZ::new(2.0, 1.0, 1.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let reference = XYZ::new(0.0_f32, 0.0, 1.0);
    let offset = offset_curve_3d(&curve, 0.5_f32, reference, 1e-3_f32);

    assert!(!offset.points.is_empty());
}

#[test]
fn test_offset_curve_variable() {
    let curve = CubicBezier::new(
        XYZ::new(0.0_f32, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    );

    let plane_normal = XYZ::new(0.0_f32, 0.0, 1.0);
    let distance_func = |t: f32| 0.5 * t;

    let offset = offset_curve_variable(&curve, distance_func, plane_normal, 1e-3_f32);

    assert!(!offset.points.is_empty());
}

#[test]
fn test_detect_self_intersection() {
    // 自相交的点集（X形）
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
    ];

    let has_intersection = detect_self_intersection(&points, 1e-3);
    assert!(has_intersection);
}

#[test]
fn test_segments_intersect() {
    let p1 = XYZ::new(0.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 1.0, 0.0);
    let p3 = XYZ::new(0.0, 1.0, 0.0);
    let p4 = XYZ::new(1.0, 0.0, 0.0);

    assert!(segments_intersect(p1, p2, p3, p4, 1e-6));
}

#[test]
fn test_trim_self_intersections() {
    let offset = OffsetCurve {
        points: vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(1.0, -1.0, 0.0),
            XYZ::new(0.0, 0.0, 0.0),
        ],
        parameters: vec![0.0, 0.33, 0.66, 1.0],
        has_self_intersection: true,
    };

    let trimmed = trim_self_intersections(&offset, 1e-3);
    assert!(!trimmed.is_empty());
}
