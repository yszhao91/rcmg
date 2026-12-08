//! 中点必须仍在原闭区间内；极小数不能因为先除二而跑到区间之外。
use rcmg_scalar::Interval64;

#[test]
fn midpoint_stays_inside_subnormal_and_extreme_intervals() {
    let tiny = f64::from_bits(1);
    for (lower, upper) in [
        (tiny, tiny),
        (tiny * 3., tiny * 3.),
        (-tiny, -tiny),
        (tiny, tiny * 2.),
        (-f64::MAX, f64::MAX),
        (f64::MAX, f64::MAX),
        (-0., -0.),
    ] {
        let interval = Interval64::new(lower, upper).unwrap();
        let middle = interval.midpoint();
        assert!(
            interval.contains(middle),
            "[{lower:e},{upper:e}] -> {middle:e}"
        );
        if lower.to_bits() == upper.to_bits() {
            assert_eq!(middle.to_bits(), lower.to_bits());
        }
    }
}
