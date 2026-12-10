//! 数值积分模块
//!
//! 提供各种数值积分方法，用于计算定积分。

mod adaptive;
pub use adaptive::{
    IntegrationError, IntegrationOptions, IntegrationReport, adaptive_simpson_with,
};

/// 梯形法则（Trapezoidal Rule）
///
/// ∫f(x)dx ≈ h/2 * [f(a) + 2∑f(xᵢ) + f(b)]
///
/// # 示例
///
/// ```
/// use rcmg_calculus::integrate::trapezoidal;
///
/// let f = |x: f64| x * x;
/// let result = trapezoidal(f, 0.0, 1.0, 100);
/// assert!((result - 1.0/3.0).abs() < 1e-4);
/// ```
pub fn trapezoidal<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64,
{
    let h = (b - a) / n as f64;
    let mut sum = 0.5 * (f(a) + f(b));

    for i in 1..n {
        let x = a + i as f64 * h;
        sum += f(x);
    }

    sum * h
}

/// 辛普森法则（Simpson's Rule）
///
/// ∫f(x)dx ≈ h/3 * [f(a) + 4∑f(x₂ᵢ₋₁) + 2∑f(x₂ᵢ) + f(b)]
///
/// # 示例
///
/// ```
/// use rcmg_calculus::integrate::simpson;
///
/// let f = |x: f64| x * x;
/// let result = simpson(f, 0.0, 1.0, 100);
/// assert!((result - 1.0/3.0).abs() < 1e-6);
/// ```
pub fn simpson<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64,
{
    assert!(n.is_multiple_of(2), "n must be even for Simpson's rule");

    let h = (b - a) / n as f64;
    let mut sum = f(a) + f(b);

    for i in 1..n {
        let x = a + i as f64 * h;
        if i % 2 == 0 {
            sum += 2.0 * f(x);
        } else {
            sum += 4.0 * f(x);
        }
    }

    sum * h / 3.0
}

/// 高斯-勒让德求积（Gauss-Legendre Quadrature）
///
/// 使用 5 点高斯求积公式
///
/// # 示例
///
/// ```
/// use rcmg_calculus::integrate::gauss_legendre_5;
///
/// let f = |x: f64| x * x;
/// let result = gauss_legendre_5(f, 0.0, 1.0);
/// assert!((result - 1.0/3.0).abs() < 1e-10);
/// ```
pub fn gauss_legendre_5<F>(f: F, a: f64, b: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    // 5 点高斯-勒让德节点和权重
    let nodes = [
        -0.906_179_845_938_664,
        -0.538_469_310_105_683_1,
        0.0,
        0.538_469_310_105_683_1,
        0.906_179_845_938_664,
    ];
    let weights = [
        0.2369268850561891,
        0.4786286704993665,
        0.5688888888888889,
        0.4786286704993665,
        0.2369268850561891,
    ];

    // 有限端点不代表端点之和或全长可表示。中点避免同号求和溢出；
    // 只有全长溢出时先减半，保留正常域与可表示极小半宽的原精度。
    let mid = a.midpoint(b);
    let length = b - a;
    let half_length = if length.is_finite() {
        length * 0.5
    } else {
        b * 0.5 - a * 0.5
    };

    let mut sum = 0.0;
    for i in 0..5 {
        let x = mid + half_length * nodes[i];
        sum += weights[i] * f(x);
    }

    sum * half_length
}

/// 自适应辛普森积分
///
/// 根据误差估计自动调整步长
///
/// 返回Result，预算/细分耗尽不返回近似成功值。需要控制工作量与诊断时使用
/// `adaptive_simpson_with`。误差为Simpson局部估计，不是认证区间上界。
pub fn adaptive_simpson<F>(
    f: F,
    a: f64,
    b: f64,
    epsilon: f64,
) -> Result<f64, IntegrationError<core::convert::Infallible>>
where
    F: Fn(f64) -> f64,
{
    adaptive_simpson_with(
        |x| Ok(f(x)),
        a,
        b,
        IntegrationOptions {
            absolute_error: epsilon,
            max_evaluations: 1_000_000,
            max_depth: 32,
        },
    )
    .map(|report| report.value)
}

/// 蒙特卡洛积分
///
/// 使用随机采样估计积分值
pub fn monte_carlo<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64,
{
    let mut sum = 0.0;
    let range = b - a;

    // 简单的伪随机数生成器（LCG）
    let mut seed = 12345u64;
    for _ in 0..n {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        let rand = seed as f64 / u64::MAX as f64;
        let x = a + range * rand;
        sum += f(x);
    }

    (sum / n as f64) * range
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trapezoidal() {
        let f = |x: f64| x * x;
        let result = trapezoidal(f, 0.0, 1.0, 100);
        assert!((result - 1.0 / 3.0).abs() < 1e-4);
    }

    #[test]
    fn test_simpson() {
        let f = |x: f64| x * x;
        let result = simpson(f, 0.0, 1.0, 100);
        assert!((result - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_gauss_legendre_5() {
        let f = |x: f64| x * x;
        let result = gauss_legendre_5(f, 0.0, 1.0);
        assert!((result - 1.0 / 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_trapezoidal_sin() {
        let f = |x: f64| x.sin();
        let result = trapezoidal(f, 0.0, core::f64::consts::PI, 1000);
        assert!((result - 2.0).abs() < 1e-3);
    }

    #[test]
    fn test_simpson_sin() {
        let f = |x: f64| x.sin();
        let result = simpson(f, 0.0, core::f64::consts::PI, 100);
        assert!((result - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_gauss_legendre_polynomial() {
        let f = |x: f64| x * x * x + 2.0 * x * x + x + 1.0;
        let result = gauss_legendre_5(f, 0.0, 2.0);
        let exact =
            2.0 * 2.0 * 2.0 * 2.0 / 4.0 + 2.0 * 2.0 * 2.0 * 2.0 / 3.0 + 2.0 * 2.0 / 2.0 + 2.0;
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
}
