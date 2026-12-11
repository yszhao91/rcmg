//! 原四个真实失败的同输入回归，以及固定规则的预算/精度/回调合同。
use core::convert::Infallible;
use rcmg_calculus::integrate::IntegrationError as Error;
use rcmg_calculus::{FixedRule, gauss_legendre_5, integrate_fixed_with, simpson, trapezoidal};
use std::cell::Cell;
#[test]
fn zero_trapezoid_subdivisions_cannot_publish_a_nonfinite_value() {
    assert_eq!(trapezoidal(|x| x * x, 0., 1., 0), Err(Error::InvalidInput));
}
#[test]
fn zero_simpson_subdivisions_cannot_publish_a_nonfinite_value() {
    assert_eq!(simpson(|x| x * x, 0., 1., 0), Err(Error::InvalidInput));
}
#[test]
fn odd_simpson_subdivisions_must_reject_without_panicking() {
    let returned = std::panic::catch_unwind(|| simpson(|x| x * x, 0., 1., 3));
    assert_eq!(returned.unwrap(), Err(Error::InvalidInput));
}
#[test]
fn invalid_gauss_bounds_must_not_evaluate_the_function() {
    let calls = Cell::new(0);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            gauss_legendre_5(
                |_| {
                    calls.set(calls.get() + 1);
                    1.
                },
                bad,
                1.
            ),
            Err(Error::InvalidInput)
        );
    }
    assert_eq!(calls.get(), 0);
}
#[test]
fn zero_domain_requires_no_callback_and_reversal_keeps_the_integral_sign() {
    for rule in [
        FixedRule::Trapezoidal { intervals: 8 },
        FixedRule::Simpson { intervals: 8 },
        FixedRule::GaussLegendre5,
    ] {
        let zero = integrate_fixed_with(
            |_: f64| -> Result<f64, &str> { panic!("零域不应求值") },
            1e308,
            1e308,
            rule,
            0,
        );
        assert_eq!(zero, Ok(0.));
        let forward =
            integrate_fixed_with(|x: f64| Ok::<_, Infallible>(x * x), 0., 1., rule, 9).unwrap();
        let backward =
            integrate_fixed_with(|x: f64| Ok::<_, Infallible>(x * x), 1., 0., rule, 9).unwrap();
        assert!((forward + backward).abs() < 1e-14);
    }
}
#[test]
fn budget_is_preflighted_and_callback_errors_are_preserved_without_more_calls() {
    let calls = Cell::new(0);
    let rule = FixedRule::Simpson { intervals: 8 };
    assert_eq!(
        integrate_fixed_with(
            |_: f64| {
                calls.set(calls.get() + 1);
                Ok::<_, &str>(1.)
            },
            0.,
            1.,
            rule,
            8
        ),
        Err(Error::EvaluationBudget)
    );
    assert_eq!(calls.get(), 0);
    let failed = integrate_fixed_with(
        |_: f64| {
            calls.set(calls.get() + 1);
            if calls.get() == 3 {
                Err("author-cancelled")
            } else {
                Ok(1.)
            }
        },
        0.,
        1.,
        rule,
        9,
    );
    assert_eq!(failed, Err(Error::Function("author-cancelled")));
    assert_eq!(calls.get(), 3);
}
#[test]
fn nonfinite_callback_and_unrepresentable_weighted_intermediate_are_not_successes() {
    assert_eq!(
        gauss_legendre_5(|_| f64::NAN, 0., 1.),
        Err(Error::NonFiniteValue)
    );
    assert_eq!(
        simpson(|_| f64::MAX, 0., 1., 2),
        Err(Error::ArithmeticRange)
    );
    // 不承诺所有有限函数值的加权中间算术都可表示；不能用0掩饰下溢。
    assert_eq!(
        gauss_legendre_5(|_| f64::from_bits(1), 0., 1.),
        Err(Error::ArithmeticRange)
    );
}
#[test]
fn native_f32_rules_use_the_original_scalar_and_polynomial_orders() {
    let a: f32 = integrate_fixed_with(
        |x: f32| Ok::<_, Infallible>(x * x),
        0_f32,
        1_f32,
        FixedRule::Simpson { intervals: 16 },
        17,
    )
    .unwrap();
    assert!((a - 1_f32 / 3.).abs() < 2e-7);
    let b: f32 = integrate_fixed_with(
        |x: f32| Ok::<_, Infallible>(x.powi(8)),
        0_f32,
        1_f32,
        FixedRule::GaussLegendre5,
        5,
    )
    .unwrap();
    assert!((b - 1_f32 / 9.).abs() < 2e-7);
}
#[test]
fn one_ulp_domain_keeps_a_representable_integral_and_extreme_zero_remains_zero() {
    let u = f64::from_bits(1);
    assert_eq!(gauss_legendre_5(|_| 1., 0., u).unwrap(), u);
    assert_eq!(trapezoidal(|_| 1., 0., u, 1).unwrap(), u);
    assert_eq!(gauss_legendre_5(|_| 0., -f64::MAX, f64::MAX).unwrap(), 0.);
}

#[test]
fn original_rules_have_distinct_known_degree_eight_values_at_four_panels() {
    // 单位域n=4的解析有理数，既不调用另一个积分器，也不只核对估计误差上界。
    let t = trapezoidal(|x| x.powi(8), 0., 1., 4).unwrap();
    let s = simpson(|x| x.powi(8), 0., 1., 4).unwrap();
    let g = gauss_legendre_5(|x| x.powi(8), 0., 1.).unwrap();
    assert!((t - 19793. / 131072.).abs() < 1e-15);
    assert!((s - 11537. / 98304.).abs() < 1e-15);
    assert!((g - 1. / 9.).abs() < 1e-15);
}
