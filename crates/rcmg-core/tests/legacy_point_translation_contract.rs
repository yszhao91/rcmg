//! 原常向量平移五意图直接消费原XYZ代数/Vec，不另造OffsetCurve结果或转发层。
use rcmg_core::XYZ;
#[test]
fn test_offset_curve() {
    let source = [
        XYZ::new(0_f64, 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(2., 0., 0.),
    ];
    let delta = XYZ::Y * 0.5;
    let moved: Vec<_> = source.iter().map(|p| *p + delta).collect();
    for (p, q) in moved.iter().zip(source) {
        assert_eq!(*p, XYZ::new(q.x, 0.5, 0.));
    }
}
#[test]
fn test_offset_curve_zero_distance() {
    let source = [XYZ::new(0_f64, 0., 0.), XYZ::new(1., 0., 0.)];
    let delta = XYZ::Y * 0.;
    let moved: Vec<_> = source.iter().map(|p| *p + delta).collect();
    assert_eq!(moved, source);
}
#[test]
fn test_offset_curve_negative_distance() {
    let source = XYZ::new(0_f32, 0., 0.);
    assert_eq!(source + XYZ::Y * (-0.5), XYZ::new(0., -0.5, 0.));
}
#[test]
fn test_offset_curve_empty() {
    let source: Vec<XYZ<f32>> = vec![];
    let moved: Vec<_> = source.iter().map(|p| *p + XYZ::Y * 0.5).collect();
    assert!(moved.is_empty());
}
#[test]
fn test_offset_curve_clone() {
    let source = vec![XYZ::new(0_f64, 0., 0.)];
    let mut cloned = source.clone();
    cloned[0] = XYZ::X;
    assert_eq!(source[0], XYZ::ZERO);
    assert_eq!(cloned[0], XYZ::X);
}
