//! 独立Fraction找到的准入边界红测；不是用求解器生成其预算答案。
use rcmg_core::XYZ;
use rcmg_geometry::segment_pair::{SegmentPairError, closest_segment_pair_checked};
use rcmg_scalar::Tolerance;

#[test]
fn rounded_budget_must_not_accept_an_exactly_over_budget_certificate() {
    let [a, b, c, d] = [
        XYZ::new(-1.25, 0.25, 1.75),
        XYZ::new(-2.0, -2.0, 1.75),
        XYZ::new(1.25, -3.25, -3.75),
        XYZ::new(3.75, 0.25, -1.5),
    ];
    // 首版返回[34.42042440318292,34.420424403183084]。
    // 该区间精确宽度减abs²为正有理数56485533391671 /
    // 356811923176489970264571492362373784095686656，普通乘法却向上取整而误放行。
    let strict = Tolerance::new(4.042583693936627e-7, 0.0, 1e-8, 1e-10).unwrap();
    assert_eq!(
        closest_segment_pair_checked(a, b, c, d, strict),
        Err(SegmentPairError::PrecisionNotMet)
    );
    let loose = Tolerance::new(1e-4, 0.0, 1e-8, 1e-10).unwrap();
    assert!(closest_segment_pair_checked(a, b, c, d, loose).is_ok());
}
