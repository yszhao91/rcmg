//! 参数曲线端点插值合同回归测试。

use rcmg_core::XYZ;

use super::super::ParametricCurve;

#[test]
fn circular_arc_preserves_explicit_endpoints_within_solver_tolerance() {
    let start = XYZ::new(0.02, 12.0, 0.0);
    let end = XYZ::new(-0.02, -11.999_999, 0.0);
    let curve = ParametricCurve::CircularArc {
        center: XYZ::new(0.0, 0.0, 0.0),
        start,
        end,
        normal: XYZ::new(0.0, 0.0, 1.0),
        clockwise: false,
    };
    let (minimum, maximum) = curve.domain();

    assert_eq!(curve.point_at(minimum), start);
    assert_eq!(curve.point_at(maximum), end);
}
