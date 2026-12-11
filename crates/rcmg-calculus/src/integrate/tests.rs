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
    let result = monte_carlo(f, 0.0, 1.0, 10000);
    assert!((result - 1.0 / 3.0).abs() < 0.01);
}
