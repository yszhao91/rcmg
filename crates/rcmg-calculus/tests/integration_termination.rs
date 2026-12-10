use rcmg_calculus::integrate::*;
fn options() -> IntegrationOptions<f64> {
    IntegrationOptions {
        absolute_error: 1e-10,
        max_evaluations: 10000,
        max_depth: 20,
    }
}
#[test]
fn polynomial_and_reverse_domain_match_analytic_integral() {
    for (a, b) in [(0., 1.), (1., 0.), (-2., 3.)] {
        let r = adaptive_simpson_with(|x: f64| Ok::<_, ()>(x.powi(4)), a, b, options()).unwrap();
        assert!((r.value - (b.powi(5) - a.powi(5)) / 5.).abs() < 1e-9);
        assert!(r.estimated_error <= options().absolute_error * 1.001);
    }
}
#[test]
fn limits_and_callback_failures_are_never_success() {
    let f = |x: f64| Ok::<_, ()>(x.exp());
    assert_eq!(
        adaptive_simpson_with(
            f,
            0.,
            1.,
            IntegrationOptions {
                max_evaluations: 2,
                ..options()
            }
        )
        .unwrap_err(),
        IntegrationError::EvaluationBudget
    );
    assert_eq!(
        adaptive_simpson_with(
            f,
            0.,
            1.,
            IntegrationOptions {
                max_depth: 0,
                ..options()
            }
        )
        .unwrap_err(),
        IntegrationError::DepthLimit
    );
    assert_eq!(
        adaptive_simpson_with(|_| Err::<f64, _>("failure"), 0., 1., options()).unwrap_err(),
        IntegrationError::Function("failure")
    );
    assert_eq!(
        adaptive_simpson_with(|_| Ok::<_, ()>(f64::NAN), 0., 1., options()).unwrap_err(),
        IntegrationError::NonFiniteValue
    );
    assert_eq!(
        adaptive_simpson_with(f, 1., 1_f64.next_up(), options()).unwrap_err(),
        IntegrationError::RoundoffLimit
    );
}
#[test]
fn zero_interval_and_f32_use_the_same_kernel() {
    let r = adaptive_simpson_with(|_| Err::<f64, _>(()), 1., 1., options()).unwrap();
    assert_eq!(r.evaluations, 0);
    let r = adaptive_simpson_with(
        |x: f32| Ok::<_, ()>(x * x),
        0_f32,
        1.,
        IntegrationOptions {
            absolute_error: 1e-5,
            max_evaluations: 64,
            max_depth: 8,
        },
    )
    .unwrap();
    assert!((r.value - 1. / 3.).abs() < 1e-6);
}

#[test]
fn invalid_domain_and_arithmetic_range_are_not_partial_success() {
    let f = |x: f64| Ok::<_, ()>(x);
    for (a, b, eps, depth) in [
        (f64::NAN, 1., 1e-6, 20),
        (0., f64::INFINITY, 1e-6, 20),
        (0., 1., 0., 20),
        (0., 1., 1e-6, 65),
    ] {
        assert_eq!(
            adaptive_simpson_with(
                f,
                a,
                b,
                IntegrationOptions {
                    absolute_error: eps,
                    max_depth: depth,
                    ..options()
                }
            )
            .unwrap_err(),
            IntegrationError::InvalidInput
        );
    }
    assert_eq!(
        adaptive_simpson_with(|_| Ok::<_, ()>(1.), -f64::MAX, f64::MAX, options()).unwrap_err(),
        IntegrationError::ArithmeticRange
    );
}
