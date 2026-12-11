//! 原积分回归；迁移正文时保留原用途。

use super::*;

#[test]
fn test_trapezoidal() {
    let f = |x: f64| x * x;
    let result = trapezoidal(f, 0.0, 1.0, 100).unwrap();
    assert!((result - 1.0 / 3.0).abs() < 1e-4);
}

#[test]
fn test_simpson() {
    let f = |x: f64| x * x;
    let result = simpson(f, 0.0, 1.0, 100).unwrap();
    assert!((result - 1.0 / 3.0).abs() < 1e-6);
}

#[test]
fn test_gauss_legendre_5() {
    let f = |x: f64| x * x;
    let result = gauss_legendre_5(f, 0.0, 1.0).unwrap();
    assert!((result - 1.0 / 3.0).abs() < 1e-10);
}

#[test]
fn test_trapezoidal_sin() {
    let f = |x: f64| x.sin();
    let result = trapezoidal(f, 0.0, core::f64::consts::PI, 1000).unwrap();
    assert!((result - 2.0).abs() < 1e-3);
}

#[test]
fn test_simpson_sin() {
    let f = |x: f64| x.sin();
    let result = simpson(f, 0.0, core::f64::consts::PI, 100).unwrap();
    assert!((result - 2.0).abs() < 1e-6);
}

#[test]
fn test_gauss_legendre_polynomial() {
    let f = |x: f64| x * x * x + 2.0 * x * x + x + 1.0;
    let result = gauss_legendre_5(f, 0.0, 2.0).unwrap();
    let exact = 2.0 * 2.0 * 2.0 * 2.0 / 4.0 + 2.0 * 2.0 * 2.0 * 2.0 / 3.0 + 2.0 * 2.0 / 2.0 + 2.0;
    assert!((result - exact).abs() < 1e-10);
}

#[test]
fn test_adaptive_simpson() {
    let f = |x: f64| x * x;
    let result = adaptive_simpson(f, 0.0, 1.0, 1e-8).unwrap();
    assert!((result - 1.0 / 3.0).abs() < 1e-6);
}

#[test]
fn test_monte_carlo() {
    let f = |x: f64| x * x;
    // 保原x²积分回归；样本现在由调用方明确给出，不再内藏LCG。
    let samples = (0..10000)
        .map(|i| (i as f64 + 0.5) / 10000.)
        .collect::<alloc::vec::Vec<_>>();
    let result = monte_carlo(f, 0.0, 1.0, &samples).unwrap();
    assert!((result - 1.0 / 3.0).abs() < 0.01);
}

// 原Stats::MonteCarlo::integrate的同输入回归，随唯一积分正文归集。
#[test]
fn test_stats_monte_carlo_integrate_original_samples() {
    let samples = [0.1_f32, 0.3, 0.5, 0.7, 0.9];
    let result = monte_carlo(|x| x * x, 0., 1., &samples).unwrap();
    assert!((result - 0.33).abs() < 1e-6);
}
