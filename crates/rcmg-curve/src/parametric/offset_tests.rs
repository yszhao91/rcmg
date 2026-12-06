//! 偏移样点预算耗尽必须显式失败，不能发布超差或非有限结果。
use super::*;

#[test]
fn exhausted_approximation_budget_does_not_report_success() {
    let curve = ParametricCurve::Ellipse {
        center: XYZ::ZERO,
        major: XYZ::new(4.0, 0.0, 0.0),
        minor: XYZ::new(0.0, 1.0, 0.0),
    };
    let context = OffsetApproximationContext {
        curve: &curve,
        distance: 0.2,
        tolerance: 1.0e-8,
    };
    let mut segments = Vec::new();
    let mut error = 0.0;
    assert!(
        approximate_interval(
            &context,
            0.0,
            core::f32::consts::PI,
            16,
            &mut segments,
            &mut error
        )
        .is_none()
    );
    assert!(segments.is_empty());
}

#[test]
fn straight_offset_matches_independent_translated_line() {
    let curve = ParametricCurve::Line {
        start: XYZ::ZERO,
        end: XYZ::new(2.0, 0.0, 0.0),
    };
    let result = curve.offset_2d(0.25, 1.0e-6).expect("直线偏移可计算");
    assert_eq!(result.segments.len(), 1);
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let actual = result.segments[0].point_at(t);
        assert!((actual - XYZ::new(2.0 * t, 0.25, 0.0)).length() <= 1.0e-6);
    }
    assert!(result.maximum_error <= 1.0e-6);
}
