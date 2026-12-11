//! 七域 N5：固定五点求积的有限大原生域；解析原函数作为独立 oracle。
use rcmg_calculus::gauss_legendre_5;

fn assert_close(actual: f64, expected: f64) {
    assert!(actual.is_finite(), "结果非有限：{actual}");
    assert!(
        (actual - expected).abs() <= 1.0e-12,
        "{actual} != {expected}"
    );
}

#[test]
fn reciprocal_on_large_positive_domain_matches_logarithmic_integral() {
    let result = gauss_legendre_5(|x| 1.0 / x, 1.0e308, 1.1e308).unwrap();
    assert_close(result, 1.1_f64.ln());
}

#[test]
fn reversed_and_negative_large_domains_preserve_orientation() {
    for (start, end, expected) in [
        (1.1e308, 1.0e308, -1.1_f64.ln()),
        (-1.1e308, -1.0e308, -1.1_f64.ln()),
        (-1.0e308, -1.1e308, 1.1_f64.ln()),
    ] {
        let evaluations = std::cell::Cell::new(0);
        let result = gauss_legendre_5(
            |x| {
                assert!(x.is_finite() && x >= start.min(end) && x <= start.max(end));
                evaluations.set(evaluations.get() + 1);
                1.0 / x
            },
            start,
            end,
        )
        .unwrap();
        assert_eq!(evaluations.get(), 5, "固定规则不应引入无界细分");
        assert_close(result, expected);
    }
}

#[test]
fn opposite_sign_large_endpoints_have_finite_half_width_and_integral() {
    // 区间全长超出f64，但半宽1e308、各采样点及积分±2均可表示。
    for (start, end, expected) in [(-1.0e308, 1.0e308, 2.0), (1.0e308, -1.0e308, -2.0)] {
        let result = gauss_legendre_5(
            |x| {
                assert!(x.is_finite() && (-1.0e308..=1.0e308).contains(&x));
                1.0e-308
            },
            start,
            end,
        )
        .unwrap();
        assert_close(result, expected);
    }
}

#[test]
fn zero_width_large_domain_does_not_evaluate_infinity() {
    for endpoint in [-1.0e308, 0.0, 1.0e308] {
        let result = gauss_legendre_5(
            |x| {
                assert_eq!(x, endpoint);
                7.0
            },
            endpoint,
            endpoint,
        )
        .unwrap();
        assert_eq!(result, 0.0);
    }
}

#[test]
fn ordinary_polynomial_and_representable_subnormal_width_stay_correct() {
    assert_close(gauss_legendre_5(|x| x * x, 0.0, 2.0).unwrap(), 8.0 / 3.0);
    let unit = f64::from_bits(1);
    let result = gauss_legendre_5(|_| 1.0, unit, 3.0 * unit).unwrap();
    assert_eq!(result, 2.0 * unit, "稳定大域映射不能破坏可表示的极小半宽");
}
