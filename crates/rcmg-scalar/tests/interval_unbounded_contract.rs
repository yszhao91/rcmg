//! 七域 N6：允许无穷边界的区间，运算后仍不能产生 NaN 端点。
use rcmg_scalar::{Interval64 as I, IntervalError};

fn assert_valid(interval: I) {
    assert!(!interval.lower().is_nan(), "非法下界：{interval:?}");
    assert!(!interval.upper().is_nan(), "非法上界：{interval:?}");
    assert!(
        interval.lower() <= interval.upper(),
        "反向区间：{interval:?}"
    );
}

#[test]
fn undefined_infinite_endpoint_arithmetic_preserves_interval_invariant() {
    let positive = I::point(f64::INFINITY).unwrap();
    let negative = I::point(f64::NEG_INFINITY).unwrap();
    for result in [
        positive + negative,
        positive - positive,
        negative - negative,
        positive.inflate(f64::INFINITY).unwrap(),
        negative.inflate(f64::INFINITY).unwrap(),
    ] {
        assert_valid(result);
        // 沿原乘法的保守策略，未定义端点不能形成错误的有限包围。
        assert_eq!(result, I::entire());
    }
}

#[test]
fn bounded_and_unbounded_operand_combinations_keep_ordered_non_nan_endpoints() {
    let bounds = [f64::NEG_INFINITY, -2.0, -0.0, 0.0, 3.0, f64::INFINITY];
    let intervals: Vec<_> = bounds
        .iter()
        .enumerate()
        .flat_map(|(index, lower)| {
            bounds[index..]
                .iter()
                .map(move |upper| I::new(*lower, *upper).unwrap())
        })
        .collect();
    for first in &intervals {
        for second in &intervals {
            for result in [*first + *second, *first - *second, *first * *second] {
                assert_valid(result);
            }
        }
        for amount in [0.0, 1.0, f64::INFINITY] {
            assert_valid(first.inflate(amount).unwrap());
        }
    }
}

#[test]
fn finite_enclosures_and_overflow_remain_conservative() {
    let first = I::new(1.0, 2.0).unwrap();
    let second = I::new(-3.0, 4.0).unwrap();
    for (result, expected) in [
        (first + second, [-2.0, 6.0]),
        (first - second, [-3.0, 5.0]),
        (first * second, [-6.0, 8.0]),
        (first.inflate(0.5).unwrap(), [0.5, 2.5]),
    ] {
        assert_valid(result);
        for value in expected {
            assert!(result.contains(value), "{result:?} 未包住 {value}");
        }
    }
    let positive = I::point(f64::MAX).unwrap();
    let negative = I::point(-f64::MAX).unwrap();
    let upper_overflow = positive + positive;
    let lower_overflow = negative + negative;
    assert_valid(upper_overflow);
    assert_valid(lower_overflow);
    assert_eq!(upper_overflow.upper(), f64::INFINITY);
    assert_eq!(lower_overflow.lower(), f64::NEG_INFINITY);
    assert!(upper_overflow.contains(f64::MAX));
    assert!(lower_overflow.contains(-f64::MAX));
}

#[test]
fn invalid_input_and_zero_divisor_keep_existing_error_contracts() {
    let finite = I::new(-1.0, 1.0).unwrap();
    assert_eq!(I::point(f64::NAN), Err(IntervalError::NaN));
    assert_eq!(finite.inflate(f64::NAN), Err(IntervalError::NaN));
    assert_eq!(finite.inflate(-1.0), Err(IntervalError::ReversedBounds));
    assert_eq!(finite / finite, Err(IntervalError::DivisionByZeroInterval));
    assert_eq!(I::point(0.0).unwrap() * I::entire(), I::entire());
    let reciprocal = I::point(1.0).unwrap() / I::new(2.0, f64::INFINITY).unwrap();
    let reciprocal = reciprocal.unwrap();
    assert_valid(reciprocal);
    assert!(reciprocal.contains(0.0) && reciprocal.contains(0.5));
}
