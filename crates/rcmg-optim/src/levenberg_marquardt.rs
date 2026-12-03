//! Levenberg-Marquardt 算法

#![allow(clippy::needless_range_loop)]
//!
//! LM 算法是一种用于非线性最小二乘问题的优化算法，
//! 结合了梯度下降和高斯-牛顿法的优点。

extern crate alloc;
use crate::least_squares::{LeastSquaresConfig, LeastSquaresMethod, solve_least_squares};
use alloc::vec::Vec;
#[cfg(test)]
use rcmg_linalg::{
    DenseMatrix, DenseVector, LinearSolveOptions, solve_linear_system as solve_dense_linear_system,
};

/// Levenberg-Marquardt 优化器
///
/// 用于求解非线性最小二乘问题：min ||f(x)||^2
///
/// # 示例
///
/// ```
/// use rcmg_optim::levenberg_marquardt::LevenbergMarquardt;
///
/// let optimizer = LevenbergMarquardt::new(100, 1e-6);
///
/// // 拟合数据到模型 y = a * x + b
/// let residual = |params: &[f64], x: f64, y: f64| {
///     params[0] * x + params[1] - y
/// };
///
/// let data = vec![(1.0, 2.1), (2.0, 4.0), (3.0, 5.9)];
/// let initial = vec![1.0, 0.0];
///
/// // let result = optimizer.fit(&initial, &data, residual);
/// ```
#[derive(Debug, Clone)]
pub struct LevenbergMarquardt {
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 收敛阈值
    pub tolerance: f64,
    /// 初始阻尼因子
    pub lambda: f64,
    /// 阻尼因子增长率
    pub lambda_up: f64,
    /// 阻尼因子衰减率
    pub lambda_down: f64,
}

impl LevenbergMarquardt {
    /// 创建新的 LM 优化器
    pub fn new(max_iterations: usize, tolerance: f64) -> Self {
        Self {
            max_iterations,
            tolerance,
            lambda: 0.01,
            lambda_up: 10.0,
            lambda_down: 0.1,
        }
    }

    /// 最小化残差平方和
    ///
    /// # 参数
    /// - `x0`: 初始参数
    /// - `residual`: 残差函数 f(x)
    /// - `jacobian`: 雅可比矩阵函数 J(x)
    pub fn minimize<F, J>(&self, x0: &[f64], residual: F, jacobian: J) -> Vec<f64>
    where
        F: Fn(&[f64]) -> Vec<f64>,
        J: Fn(&[f64]) -> Vec<Vec<f64>>,
    {
        let config = LeastSquaresConfig {
            method: LeastSquaresMethod::LevenbergMarquardt,
            max_iterations: self.max_iterations,
            residual_tolerance: self.tolerance,
            gradient_tolerance: self.tolerance,
            step_tolerance: self.tolerance,
            initial_damping: self.lambda,
            ..LeastSquaresConfig::default()
        };
        solve_least_squares(x0, &config, residual, jacobian).parameters
    }
}

// 辅助函数

#[cfg(test)]
#[allow(dead_code)]
fn vector_norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

#[cfg(test)]
#[allow(dead_code)]
fn vector_subtract(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b.iter()).map(|(x, y)| x - y).collect()
}

#[cfg(test)]
fn transpose(m: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if m.is_empty() {
        return Vec::new();
    }

    let rows = m.len();
    let cols = m[0].len();
    let mut result = vec![vec![0.0; rows]; cols];

    for i in 0..rows {
        for j in 0..cols {
            result[j][i] = m[i][j];
        }
    }

    result
}

#[cfg(test)]
fn matrix_multiply(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }

    let n = a.len();
    let m = b[0].len();
    let k = b.len();
    let mut result = vec![vec![0.0; m]; n];

    for i in 0..n {
        for j in 0..m {
            for p in 0..k {
                result[i][j] += a[i][p] * b[p][j];
            }
        }
    }

    result
}

#[cfg(test)]
#[allow(dead_code)]
fn matrix_vector_multiply(m: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    m.iter()
        .map(|row| row.iter().zip(v.iter()).map(|(a, b)| a * b).sum())
        .collect()
}

/// 兼容旧测试入口，实际算法统一委托给 `rcmg-linalg`。
#[cfg(test)]
fn solve_linear_system(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<f64>> {
    let matrix = DenseMatrix::from_rows(a).ok()?;
    let right_hand_side = DenseVector::new(b.to_vec()).ok()?;
    solve_dense_linear_system(&matrix, &right_hand_side, LinearSolveOptions::default())
        .ok()
        .map(|report| report.solution.into_values())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lm_linear_fit() {
        let optimizer = LevenbergMarquardt::new(100, 1e-6);

        // 拟合线性模型 y = a*x + b 到数据点
        let data = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x + params[1] - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| data.iter().map(|(x, _y)| vec![*x, 1.0]).collect();

        let initial = vec![1.0, 0.0];
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 应该拟合到 y = 2x
        assert!((result[0] - 2.0).abs() < 0.01);
        assert!(result[1].abs() < 0.01);
    }

    #[test]
    fn test_lm_quadratic_fit() {
        let optimizer = LevenbergMarquardt::new(100, 1e-6);

        // 拟合二次模型 y = a*x^2 + b*x + c
        let data = [(1.0, 1.0), (2.0, 4.0), (3.0, 9.0)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x * x + params[1] * x + params[2] - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| data.iter().map(|(x, _y)| vec![x * x, *x, 1.0]).collect();

        let initial = vec![0.5, 0.5, 0.5];
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 应该拟合到 y = x^2
        assert!((result[0] - 1.0).abs() < 0.01);
        assert!(result[1].abs() < 0.01);
        assert!(result[2].abs() < 0.01);
    }

    #[test]
    fn test_solve_linear_system() {
        // 求解 2x + y = 5, x + 3y = 6
        let a = vec![vec![2.0, 1.0], vec![1.0, 3.0]];
        let b = vec![5.0, 6.0];

        let x = solve_linear_system(&a, &b).unwrap();

        // 验证解：2*1.8 + 1.4 = 5, 1.8 + 3*1.4 = 6
        // 实际解：x = 9/5 = 1.8, y = 7/5 = 1.4
        assert!((x[0] - 1.8).abs() < 1e-6, "x[0] = {}", x[0]);
        assert!((x[1] - 1.4).abs() < 1e-6, "x[1] = {}", x[1]);
    }

    #[test]
    fn test_lm_exponential_fit() {
        let optimizer = LevenbergMarquardt::new(200, 1e-6);

        // 拟合指数模型 y = a * exp(b * x)
        let data = [(0.0, 1.0), (1.0, 2_718.0 / 1_000.0), (2.0, 7.389)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * (params[1] * x).exp() - y)
                .collect()
        };

        let jacobian = |params: &[f64]| {
            data.iter()
                .map(|(x, _y)| {
                    let exp_bx = (params[1] * x).exp();
                    vec![exp_bx, params[0] * x * exp_bx]
                })
                .collect()
        };

        let initial = vec![0.5, 0.5];
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 应该拟合到 y = exp(x)，即 a=1, b=1
        assert!((result[0] - 1.0).abs() < 0.1);
        assert!((result[1] - 1.0).abs() < 0.1);
    }

    #[test]
    fn test_lm_overdetermined_system() {
        let optimizer = LevenbergMarquardt::new(100, 1e-6);

        // 超定系统：5 个数据点拟合 2 个参数
        let data = [(1.0, 2.1), (2.0, 3.9), (3.0, 6.1), (4.0, 7.9), (5.0, 10.1)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x + params[1] - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| data.iter().map(|(x, _y)| vec![*x, 1.0]).collect();

        let initial = vec![1.0, 0.0];
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 应该拟合到 y ≈ 2x
        assert!((result[0] - 2.0).abs() < 0.2);
        assert!(result[1].abs() < 0.5);
    }

    #[test]
    fn test_lm_zero_residual() {
        let optimizer = LevenbergMarquardt::new(100, 1e-6);

        // 完美拟合的数据
        let data = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x + params[1] - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| data.iter().map(|(x, _y)| vec![*x, 1.0]).collect();

        let initial = vec![2.0, 0.0]; // 从正确解开始
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 应该保持在正确解
        assert!((result[0] - 2.0).abs() < 1e-6);
        assert!(result[1].abs() < 1e-6);
    }

    #[test]
    fn test_lm_large_residual() {
        let optimizer = LevenbergMarquardt::new(500, 1e-6);

        // 从远离最优解的初始点开始
        let data = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x + params[1] - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| data.iter().map(|(x, _y)| vec![*x, 1.0]).collect();

        let initial = vec![100.0, 100.0]; // 远离最优解
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 应该能收敛到正确解
        assert!((result[0] - 2.0).abs() < 0.1);
        assert!(result[1].abs() < 0.1);
    }

    #[test]
    fn test_lm_damping_adaptation() {
        let mut optimizer = LevenbergMarquardt::new(100, 1e-6);
        optimizer.lambda = 1.0; // 较大的初始阻尼

        let data = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x + params[1] - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| data.iter().map(|(x, _y)| vec![*x, 1.0]).collect();

        let initial = vec![1.0, 0.0];
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 即使初始阻尼较大，也应该能收敛
        assert!((result[0] - 2.0).abs() < 0.1);
        assert!(result[1].abs() < 0.1);
    }

    #[test]
    fn test_lm_3_parameters() {
        let optimizer = LevenbergMarquardt::new(200, 1e-6);

        // 拟合三次多项式 y = a*x^3 + b*x^2 + c*x
        let data = [(1.0, 1.0), (2.0, 8.0), (3.0, 27.0)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x * x * x + params[1] * x * x + params[2] * x - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| {
            data.iter()
                .map(|(x, _y)| vec![x * x * x, x * x, *x])
                .collect()
        };

        let initial = vec![0.5, 0.5, 0.5];
        let result = optimizer.minimize(&initial, residual, jacobian);

        // 应该拟合到 y = x^3
        assert!((result[0] - 1.0).abs() < 0.1);
        assert!(result[1].abs() < 0.1);
        assert!(result[2].abs() < 0.1);
    }

    #[test]
    fn test_lm_convergence_tolerance() {
        let optimizer_loose = LevenbergMarquardt::new(100, 1e-3);
        let optimizer_tight = LevenbergMarquardt::new(100, 1e-8);

        let data = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)];

        let residual = |params: &[f64]| {
            data.iter()
                .map(|(x, y)| params[0] * x + params[1] - y)
                .collect()
        };

        let jacobian = |_params: &[f64]| data.iter().map(|(x, _y)| vec![*x, 1.0]).collect();

        let initial = vec![1.0, 0.0];

        let result_loose = optimizer_loose.minimize(&initial, residual, jacobian);
        let result_tight = optimizer_tight.minimize(&initial, residual, jacobian);

        // 两者都应该收敛
        assert!((result_loose[0] - 2.0).abs() < 0.1);
        assert!((result_tight[0] - 2.0).abs() < 0.1);
    }

    #[test]
    fn test_solve_linear_system_3x3() {
        // 求解 3x3 系统
        let a = vec![
            vec![2.0, 1.0, 1.0],
            vec![1.0, 3.0, 2.0],
            vec![1.0, 2.0, 2.0],
        ];
        let b = vec![4.0, 5.0, 6.0];

        let x = solve_linear_system(&a, &b).unwrap();

        // 验证解
        let residual_0 = (2.0 * x[0] + x[1] + x[2] - 4.0).abs();
        let residual_1 = (x[0] + 3.0 * x[1] + 2.0 * x[2] - 5.0).abs();
        let residual_2 = (x[0] + 2.0 * x[1] + 2.0 * x[2] - 6.0).abs();

        assert!(residual_0 < 1e-6);
        assert!(residual_1 < 1e-6);
        assert!(residual_2 < 1e-6);
    }

    #[test]
    fn test_solve_linear_system_singular() {
        // 奇异矩阵
        let a = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
        let b = vec![3.0, 6.0];

        let result = solve_linear_system(&a, &b);

        // 应该返回 None
        assert!(result.is_none());
    }

    #[test]
    fn test_transpose() {
        let m = vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]];

        let mt = transpose(&m);

        assert_eq!(mt.len(), 3);
        assert_eq!(mt[0].len(), 2);
        assert_eq!(mt[0][0], 1.0);
        assert_eq!(mt[1][1], 5.0);
        assert_eq!(mt[2][0], 3.0);
    }

    #[test]
    fn test_matrix_multiply() {
        let a = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let b = vec![vec![5.0, 6.0], vec![7.0, 8.0]];

        let c = matrix_multiply(&a, &b);

        assert_eq!(c[0][0], 19.0); // 1*5 + 2*7
        assert_eq!(c[0][1], 22.0); // 1*6 + 2*8
        assert_eq!(c[1][0], 43.0); // 3*5 + 4*7
        assert_eq!(c[1][1], 50.0); // 3*6 + 4*8
    }
}
