use rcmg_topo::ParametricCurve2D;

use super::intersect_parameter_curves;

#[test]
fn short_perpendicular_segments_are_not_misclassified_as_parallel() {
    let horizontal = ParametricCurve2D::Line {
        origin: [-0.0005, 0.0],
        direction: [0.001, 0.0],
    };
    let vertical = ParametricCurve2D::Line {
        origin: [0.0, -0.0005],
        direction: [0.0, 0.001],
    };

    let intersections = intersect_parameter_curves(
        &horizontal,
        (0.0, 1.0),
        &vertical,
        (0.0, 1.0),
        0.0,
        1.0e-7,
        4,
    )
    .expect("短线段求交不应超过确定性预算");

    assert_eq!(intersections.len(), 1);
    assert!((intersections[0].first - 0.5).abs() <= 1.0e-6);
    assert!((intersections[0].second - 0.5).abs() <= 1.0e-6);
}
