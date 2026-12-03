//! 质量积分预算的尺度合同。

use super::ExactMassPropertiesOptions;

#[test]
fn integrity_budget_scales_and_remains_bounded() {
    let small = ExactMassPropertiesOptions::for_integrity_extent(0.01);
    let medium = ExactMassPropertiesOptions::for_integrity_extent(10.0);
    let large = ExactMassPropertiesOptions::for_integrity_extent(10_000.0);

    assert_eq!(small.chord_tolerance, 1.0e-5);
    assert!((medium.chord_tolerance - 5.0e-3).abs() <= f32::EPSILON);
    assert_eq!(large.chord_tolerance, 5.0e-2);
    assert_eq!(medium.max_curve_depth, 10);
    assert_eq!(medium.volume_tolerance, 1.0e-12);
}
