//! 先保留真实旧入口反例；新合同将复用同一Curve偏移Owner。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
#[test]
fn small_valid_line_offset_is_not_rejected_by_fixed_world_threshold() {
    let curve: ParametricCurve = ParametricCurve::Line {
        start: XYZ::ZERO,
        end: XYZ::new(1e-12, 0.0, 0.0),
    };
    assert!(curve.is_valid());
    let result = curve.offset_2d(1e-13, 1e-18);
    assert!(
        result.is_ok(),
        "合法小尺度被固定距离/速度门槛拒绝: {result:?}"
    );
}
#[test]
fn xy_left_offset_uses_a_unit_direction_for_sloped_spatial_line() {
    let curve: ParametricCurve = ParametricCurve::Line {
        start: XYZ::ZERO,
        end: XYZ::new(2.0, 0.0, 2.0),
    };
    let result = curve.offset_2d(0.25, 1e-6).expect("斜线的XY左向合法");
    let point = result.segments[0].point_at(0.5);
    assert!(
        (point.y - 0.25).abs() < 1e-6,
        "XY偏移不应缩成0.1767767: {point:?}"
    );
    assert!((point.x - 1.0).abs() < 1e-6 && (point.z - 1.0).abs() < 1e-6);
}
