//! 直线的解析距离是独立oracle：非采样参数处也必须被连续曲线覆盖。
use super::*;

fn line() -> ExactIntersectionSpline3 {
    ExactIntersectionSpline3::new(
        vec![[
            XYZ::ZERO,
            XYZ::new(1.0 / 3.0, 0.0, 0.0),
            XYZ::new(2.0 / 3.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
        ]],
        false,
        1e-6,
    )
    .unwrap()
}

#[test]
fn seed_between_the_old_four_samples_is_covered() {
    assert!(point_near_curve(
        XYZ::new(0.123456, 0.0, 0.0),
        &line(),
        1e-5
    ));
}

#[test]
fn nearby_parallel_curve_outside_the_distance_contract_is_not_covered() {
    assert!(!point_near_curve(
        XYZ::new(0.123456, 0.001, 0.0),
        &line(),
        1e-4
    ));
}
