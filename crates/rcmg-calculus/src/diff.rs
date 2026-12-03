//! 数值微分模块
//!
//! 提供各种数值微分方法，用于计算函数的导数、梯度和雅可比矩阵。

/// 前向差分法计算导数
///
/// f'(x) ≈ (f(x + h) - f(x)) / h
///
/// # 示例
///
/// ```
/// use rcmg_calculus::diff::forward_diff;
///
/// let f = |x: f64| x * x;
/// let derivative = forward_diff(f, 2.0, 1e-5);
/// assert!((derivative - 4.0).abs() < 1e-3);
/// ```
pub fn forward_diff<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    (f(x + h) - f(x)) / h
}

/// 后向差分法计算导数
///
/// f'(x) ≈ (f(x) - f(x - h)) / h
pub fn backward_diff<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    (f(x) - f(x - h)) / h
}

/// 中心差分法计算导数（更精确）
///
/// f'(x) ≈ (f(x + h) - f(x - h)) / (2h)
///
/// # 示例
///
/// ```
/// use rcmg_calculus::diff::central_diff;
///
/// let f = |x: f64| x * x;
/// let derivative = central_diff(f, 2.0, 1e-5);
/// assert!((derivative - 4.0).abs() < 1e-6);
/// ```
pub fn central_diff<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    (f(x + h) - f(x - h)) / (2.0 * h)
}

/// 计算标量函数的梯度（多变量）
///
/// ∇f = [∂f/∂x₁, ∂f/∂x₂, ..., ∂f/∂xₙ]
///
/// # 示例
///
/// ```
/// use rcmg_calculus::diff::gradient;
///
/// // f(x, y) = x² + y²
/// let f = |vars: &[f64]| vars[0] * vars[0] + vars[1] * vars[1];
/// let point = vec![3.0, 4.0];
/// let grad = gradient(f, &point, 1e-5);
///
/// assert!((grad[0] - 6.0).abs() < 1e-3);
/// assert!((grad[1] - 8.0).abs() < 1e-3);
/// ```
pub fn gradient<F>(f: F, x: &[f64], h: f64) -> Vec<f64>
where
    F: Fn(&[f64]) -> f64,
{
    let n = x.len();
    let mut grad = vec![0.0; n];
    let mut x_plus = x.to_vec();
    let mut x_minus = x.to_vec();

    for i in 0..n {
        x_plus[i] = x[i] + h;
        x_minus[i] = x[i] - h;

        grad[i] = (f(&x_plus) - f(&x_minus)) / (2.0 * h);

        x_plus[i] = x[i];
        x_minus[i] = x[i];
    }

    grad
}

/// 计算雅可比矩阵
///
/// `J[i][j] = ∂fᵢ/∂xⱼ`
///
/// # 示例
///
/// ```
/// use rcmg_calculus::diff::jacobian;
///
/// // f₁(x, y) = x² + y
/// // f₂(x, y) = x + y²
/// let f = |vars: &[f64]| vec![
///     vars[0] * vars[0] + vars[1],
///     vars[0] + vars[1] * vars[1],
/// ];
///
/// let point = vec![2.0, 3.0];
/// let jac = jacobian(f, &point, 1e-5);
///
/// // J = [[2x, 1], [1, 2y]] at (2, 3)
/// assert!((jac[0][0] - 4.0).abs() < 1e-3);
/// assert!((jac[0][1] - 1.0).abs() < 1e-3);
/// assert!((jac[1][0] - 1.0).abs() < 1e-3);
/// assert!((jac[1][1] - 6.0).abs() < 1e-3);
/// ```
pub fn jacobian<F>(f: F, x: &[f64], h: f64) -> Vec<Vec<f64>>
where
    F: Fn(&[f64]) -> Vec<f64>,
{
    let n = x.len();
    let fx = f(x);
    let m = fx.len();

    let mut jac = vec![vec![0.0; n]; m];
    let mut x_plus = x.to_vec();
    let mut x_minus = x.to_vec();

    for j in 0..n {
        x_plus[j] = x[j] + h;
        x_minus[j] = x[j] - h;

        let f_plus = f(&x_plus);
        let f_minus = f(&x_minus);

        for i in 0..m {
            jac[i][j] = (f_plus[i] - f_minus[i]) / (2.0 * h);
        }

        x_plus[j] = x[j];
        x_minus[j] = x[j];
    }

    jac
}

/// 计算二阶导数（使用中心差分）
///
/// f''(x) ≈ (f(x + h) - 2f(x) + f(x - h)) / h²
pub fn second_derivative<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    (f(x + h) - 2.0 * f(x) + f(x - h)) / (h * h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_forward_diff() {
        let f = |x: f64| x * x;
        let derivative = forward_diff(f, 2.0, 1e-5);
        assert!((derivative - 4.0).abs() < 1e-3);
    }

    #[test]
    fn test_backward_diff() {
        let f = |x: f64| x * x;
        let derivative = backward_diff(f, 2.0, 1e-5);
        assert!((derivative - 4.0).abs() < 1e-3);
    }

    #[test]
    fn test_central_diff() {
        let f = |x: f64| x * x;
        let derivative = central_diff(f, 2.0, 1e-5);
        assert!((derivative - 4.0).abs() < 1e-6);
    }

    #[test]
    fn test_central_diff_sin() {
        let f = |x: f64| x.sin();
        let derivative = central_diff(f, 0.0, 1e-5);
        assert!((derivative - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_gradient() {
        let f = |vars: &[f64]| vars[0] * vars[0] + vars[1] * vars[1];
        let point = vec![3.0, 4.0];
        let grad = gradient(f, &point, 1e-5);

        assert!((grad[0] - 6.0).abs() < 1e-3);
        assert!((grad[1] - 8.0).abs() < 1e-3);
    }

    #[test]
    fn test_jacobian() {
        let f = |vars: &[f64]| vec![vars[0] * vars[0] + vars[1], vars[0] + vars[1] * vars[1]];

        let point = vec![2.0, 3.0];
        let jac = jacobian(f, &point, 1e-5);

        assert!((jac[0][0] - 4.0).abs() < 1e-3);
        assert!((jac[0][1] - 1.0).abs() < 1e-3);
        assert!((jac[1][0] - 1.0).abs() < 1e-3);
        assert!((jac[1][1] - 6.0).abs() < 1e-3);
    }

    #[test]
    fn test_second_derivative() {
        let f = |x: f64| x * x * x;
        let second_deriv = second_derivative(f, 2.0, 1e-4);
        assert!((second_deriv - 12.0).abs() < 1e-2);
    }

    #[test]
    fn test_gradient_3d() {
        let f = |vars: &[f64]| vars[0] * vars[0] + vars[1] * vars[1] + vars[2] * vars[2];
        let point = vec![1.0, 2.0, 3.0];
        let grad = gradient(f, &point, 1e-5);

        assert!((grad[0] - 2.0).abs() < 1e-3);
        assert!((grad[1] - 4.0).abs() < 1e-3);
        assert!((grad[2] - 6.0).abs() < 1e-3);
    }
}
