use rcmg_core::reduction::{MeanError, mean};

#[test]
fn repeated_largest_and_smallest_values_keep_representable_mean() {
    assert_eq!(mean([f64::MAX; 3].into_iter()), Ok(f64::MAX));
    let tiny = f64::from_bits(1);
    assert_eq!(mean([tiny; 3].into_iter()), Ok(tiny));
    assert_eq!(mean([f32::MAX; 3].into_iter()), Ok(f32::MAX));
}
#[test]
fn opposite_large_values_do_not_overflow_the_difference() {
    assert_eq!(mean([f64::MAX, -f64::MAX].into_iter()), Ok(0.));
    assert_eq!(mean([-f32::MAX, f32::MAX].into_iter()), Ok(0.));
    assert_eq!(mean([8_f64, 4., 0.].into_iter()), Ok(4.));
}
#[test]
fn empty_and_nonfinite_inputs_are_explicit_not_nan_or_zero() {
    assert_eq!(mean(core::iter::empty::<f64>()), Err(MeanError::Empty));
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(mean([1., value].into_iter()), Err(MeanError::NonFinite));
    }
}
#[test]
fn source_is_consumed_once_and_not_collected_or_replayed() {
    let mut calls = 0;
    let result = mean((0..1000).map(|i| {
        calls += 1;
        i as f64
    }));
    assert_eq!(calls, 1000);
    assert_eq!(result, Ok(499.5));
}
