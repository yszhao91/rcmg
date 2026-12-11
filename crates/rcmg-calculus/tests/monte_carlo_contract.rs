use core::{cell::Cell, convert::Infallible};
use rcmg_calculus::{integrate::IntegrationError as Error, monte_carlo, monte_carlo_with};

#[test]
fn supplied_samples_keep_precision_direction_and_author_bytes() {
    let samples = [0.1_f64, 0.3, 0.5, 0.7, 0.9];
    let original = samples.map(f64::to_bits);
    let value = monte_carlo(|x| x * x, 0., 1., &samples).unwrap();
    assert!((value - 0.33).abs() < 1e-15);
    assert!((monte_carlo(|x| x * x, 1., 0., &samples).unwrap() + 0.33).abs() < 1e-15);
    assert_eq!(samples.map(f64::to_bits), original);
    // 反转区间改变同一u的映射位置，非对称有限样本不保证恰为原估计取负。
    assert!((monte_carlo(|x| x, 0., 1., &[0.1_f64]).unwrap() - 0.1).abs() < 1e-15);
    assert!((monte_carlo(|x| x, 1., 0., &[0.1_f64]).unwrap() + 0.9).abs() < 1e-15);
    let value: f32 = monte_carlo(|x| x * x, 0_f32, 1., &[0.25, 0.75]).unwrap();
    assert_eq!(value, 0.3125);
}
#[test]
fn preflight_rejects_empty_invalid_bounds_samples_and_budget_before_callback() {
    let calls = Cell::new(0);
    let run = |a, b, s: &[f64], budget| {
        monte_carlo_with(
            |x| {
                calls.set(calls.get() + 1);
                Ok::<_, Infallible>(x)
            },
            a,
            b,
            s,
            budget,
        )
    };
    assert_eq!(run(0., 1., &[], 0), Err(Error::InvalidInput));
    assert_eq!(run(f64::NAN, 1., &[0.5], 1), Err(Error::InvalidInput));
    assert_eq!(run(0., f64::INFINITY, &[0.5], 1), Err(Error::InvalidInput));
    for u in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        assert_eq!(run(0., 1., &[0.5, u], 2), Err(Error::InvalidInput));
    }
    assert_eq!(run(0., 1., &[0.5], 0), Err(Error::EvaluationBudget));
    assert_eq!(calls.get(), 0);
}
#[test]
fn zero_domain_has_no_function_call_and_unit_endpoints_remain_exact() {
    let calls = Cell::new(0);
    assert_eq!(
        monte_carlo_with(
            |_| {
                calls.set(1);
                Err::<f64, _>("unused")
            },
            2.,
            2.,
            &[0.],
            1
        ),
        Ok(0.)
    );
    assert_eq!(calls.get(), 0);
    let mut points = Vec::new();
    assert_eq!(
        monte_carlo(
            |x| {
                points.push(x);
                1.
            },
            2.,
            3.,
            &[0., 1.]
        ),
        Ok(1.)
    );
    assert_eq!(points, [2., 3.]);
}
#[test]
fn original_callback_error_and_cancellation_stop_immediately() {
    #[derive(Debug, PartialEq)]
    struct Cancel(u32);
    let mut calls = 0;
    let r = monte_carlo_with(
        |_| {
            calls += 1;
            if calls == 2 {
                Err(Cancel(17))
            } else {
                Ok(1_f64)
            }
        },
        0.,
        1.,
        &[0., 0.5, 1.],
        3,
    );
    assert_eq!(r, Err(Error::Function(Cancel(17))));
    assert_eq!(calls, 2);
    assert_eq!(
        monte_carlo(|_| f64::NAN, 0., 1., &[0.5]),
        Err(Error::NonFiniteValue)
    );
}
#[test]
fn large_and_subnormal_domains_preserve_representable_results() {
    let r = monte_carlo(|_| 1e-308, -f64::MAX, f64::MAX, &[0., 0.5, 1.]).unwrap();
    assert!((r - 3.595386269724631).abs() < 2e-15);
    let tiny = f64::from_bits(1);
    assert_eq!(monte_carlo(|_| 1., 0., tiny, &[0.5]), Ok(tiny));
    assert_eq!(
        monte_carlo(|_| f64::MAX, 0., 1., &[0., 0.5, 1.]),
        Ok(f64::MAX)
    );
}
#[test]
fn nonrepresentable_results_are_errors_while_small_constant_mean_survives() {
    assert_eq!(
        monte_carlo(|_| f64::MAX, 0., 2., &[0.5]),
        Err(Error::ArithmeticRange)
    );
    assert_eq!(
        monte_carlo(|_| f64::from_bits(1), 0., 1., &[0., 1.]),
        Ok(f64::from_bits(1))
    );
    assert_eq!(
        monte_carlo(|_| 1e-300, 0., 1e-300, &[0.5]),
        Err(Error::ArithmeticRange)
    );
}
