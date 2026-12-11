use super::*;
use crate::bezier::QuadraticBezier;

#[test]
fn test_sample_curve() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let samples = sample_curve(&curve, 5);
    assert_eq!(samples.len(), 5);
    assert_eq!(samples[0], curve.p0);
    assert_eq!(samples[4], curve.p2);
}

#[test]
fn test_project_point_to_curve() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let point = XYZ::new(1.0, 0.0, 0.0);
    let (t, projected) = project_point_to_curve(point, &curve, 50);

    assert!((0.0..=1.0).contains(&t));
    assert!(projected.x >= 0.0 && projected.x <= 2.0);
}

#[test]
fn test_offset_curve() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let offset = checked_offset(&curve, 0.5);
    assert_eq!(offset.len(), 10);
}

#[test]
fn test_curve_length() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let length = curve_length(&curve, 0.0, 1.0, 1e-5).unwrap();
    // 直线的长度应该接近 2.0
    assert!((length - 2.0).abs() < 0.1);
}

#[test]
fn test_sample_curve_two_points() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 2.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let samples = sample_curve(&curve, 2);
    assert_eq!(samples.len(), 2);
    assert_eq!(samples[0], curve.p0);
    assert_eq!(samples[1], curve.p2);
}

#[test]
fn test_project_point_on_curve() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let point = XYZ::new(1.0, 0.0, 0.0);
    let (_t, projected) = project_point_to_curve(point, &curve, 50);

    // 点在曲线上，投影点应该非常接近
    assert!((projected - point).length() < 0.1);
}

#[test]
fn test_offset_curve_zero_distance() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let offset = checked_offset(&curve, 0.0);
    assert_eq!(offset.len(), 10);

    // 零偏移应该接近原曲线
    for (i, offset_point) in offset.iter().enumerate() {
        let t = i as f32 / 9.0;
        let original = curve.evaluate(t);
        assert!((*offset_point - original).length() < 0.1);
    }
}

#[test]
fn test_curve_length_zero_range() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let length = curve_length(&curve, 0.5, 0.5, 1e-5).unwrap();
    assert!(length.abs() < 0.01);
}

#[test]
fn test_adaptive_subdivide_straight_line() {
    let curve = QuadraticBezier::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    );

    let points = adaptive_subdivide(&curve, 0.1, 5, 100);
    // 直线不需要太多细分
    assert!(points.len() >= 5);
    assert!(points.len() <= 100);
}

// 原两项偏移断言直接消费唯一Curve入口；不恢复生产转发层。
fn checked_offset(curve: &impl Curve<f32>, distance: f32) -> alloc::vec::Vec<XYZ<f32>> {
    use crate::offset::*;
    sample_offset_curve(
        curve,
        |_| distance,
        OffsetDirection::CrossTangent(XYZ::Z),
        OffsetOptions {
            sampling: OffsetSampling::Uniform { points: 10 },
            max_output_points: 10,
            max_evaluations: 10,
        },
        |_| true,
    )
    .unwrap()
    .points
}
