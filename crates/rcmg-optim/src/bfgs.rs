//! BFGS 拟牛顿法

#![allow(clippy::needless_range_loop)]
//!
//! BFGS (Broyden-Fletcher-Goldfarb-Shanno) 是一种拟牛顿法，
//! 通过迭代更新 Hessian 矩阵的近似来避免直接计算 Hessian。

extern crate alloc;
use alloc::vec::Vec;

/// BFGS 优化器
///
/// 使用 BFGS 拟牛顿法求解无约束优化问题。
///
/// # 示例
///
/// ```
/// use rcmg_optim::bfgs::BFGS;
///
/// let optimizer = BFGS::new(100, 1e-6);
///
/// // 最小化 f(x) = x^2 + y^2
/// let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];
///
/// let initial = vec![1.0, 1.0];
/// let result = optimizer.minimize(&initial, gradient);
/// ```
#[derive(Debug, Clone)]
pub struct BFGS {
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 收敛阈值
    pub tolerance: f64,
}

impl BFGS {
    /// 创建新的 BFGS 优化器
    pub fn new(max_iterations: usize, tolerance: f64) -> Self {
        Self {
            max_iterations,
            tolerance,
        }
    }

    /// 最小化目标函数
    pub fn minimize<F>(&self, x0: &[f64], gradient: F) -> Vec<f64>
    where
        F: Fn(&[f64]) -> Vec<f64>,
    {
        let n = x0.len();
        let mut x = x0.to_vec();
        let mut h = identity_matrix(n); // 初始 Hessian 逆矩阵为单位矩阵

        for _ in 0..self.max_iterations {
            let grad = gradient(&x);

            // 检查收敛
            if vector_norm(&grad) < self.tolerance {
                break;
            }

            // 计算搜索方向：d = -H * grad
            let d = matrix_vector_multiply(&h, &grad);
            let d = vector_scale(&d, -1.0);

            // 线搜索确定步长
            let alpha = backtracking_line_search(&x, &d, &gradient, 0.3, 0.8);

            // 更新位置
            let x_new = vector_add(&x, &vector_scale(&d, alpha));

            // 计算梯度差
            let grad_new = gradient(&x_new);
            let s = vector_subtract(&x_new, &x);
            let y = vector_subtract(&grad_new, &grad);

            // BFGS 更新 Hessian 逆矩阵
            let sy = vector_dot(&s, &y);
            if sy.abs() > 1e-10 {
                h = bfgs_update(&h, &s, &y);
            }

            x = x_new;
        }

        x
    }
}

/// BFGS 更新公式
fn bfgs_update(h: &[Vec<f64>], s: &[f64], y: &[f64]) -> Vec<Vec<f64>> {
    let n = h.len();
    let sy = vector_dot(s, y);

    if sy.abs() < 1e-10 {
        return h.to_vec();
    }

    let rho = 1.0 / sy;

    // I - rho * s * y^T
    let mut i_minus_rho_sy = identity_matrix(n);
    for i in 0..n {
        for j in 0..n {
            i_minus_rho_sy[i][j] -= rho * s[i] * y[j];
        }
    }

    // (I - rho * s * y^T) * H
    let temp1 = matrix_multiply(&i_minus_rho_sy, h);

    // (I - rho * y * s^T)
    let mut i_minus_rho_ys = identity_matrix(n);
    for i in 0..n {
        for j in 0..n {
            i_minus_rho_ys[i][j] -= rho * y[i] * s[j];
        }
    }

    // (I - rho * s * y^T) * H * (I - rho * y * s^T)
    let temp2 = matrix_multiply(&temp1, &i_minus_rho_ys);

    // rho * s * s^T
    let mut ss = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            ss[i][j] = rho * s[i] * s[j];
        }
    }

    // H_new = temp2 + rho * s * s^T
    matrix_add(&temp2, &ss)
}

/// 回溯线搜索
fn backtracking_line_search<F>(x: &[f64], d: &[f64], gradient: &F, c: f64, tau: f64) -> f64
where
    F: Fn(&[f64]) -> Vec<f64>,
{
    let mut alpha = 1.0;
    let grad = gradient(x);
    let grad_d = vector_dot(&grad, d);

    // 如果搜索方向不是下降方向，返回小步长
    if grad_d >= 0.0 {
        return 0.01;
    }

    for _ in 0..20 {
        let x_new = vector_add(x, &vector_scale(d, alpha));
        let grad_new = gradient(&x_new);
        let grad_new_norm = vector_norm(&grad_new);
        let grad_norm = vector_norm(&grad);

        // 修正的 Armijo 条件：梯度范数应该减小
        if grad_new_norm <= grad_norm * (1.0 - c * alpha) {
            break;
        }

        alpha *= tau;
    }

    alpha
}

// 辅助函数

fn identity_matrix(n: usize) -> Vec<Vec<f64>> {
    let mut m = vec![vec![0.0; n]; n];
    for i in 0..n {
        m[i][i] = 1.0;
    }
    m
}

fn vector_norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

fn vector_dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn vector_add(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b.iter()).map(|(x, y)| x + y).collect()
}

fn vector_subtract(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b.iter()).map(|(x, y)| x - y).collect()
}

fn vector_scale(v: &[f64], s: f64) -> Vec<f64> {
    v.iter().map(|x| x * s).collect()
}

fn matrix_vector_multiply(m: &[Vec<f64>], v: &[f64]) -> Vec<f64> {
    m.iter()
        .map(|row| row.iter().zip(v.iter()).map(|(a, b)| a * b).sum())
        .collect()
}

fn matrix_multiply(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    let m = b[0].len();
    let mut result = vec![vec![0.0; m]; n];

    for i in 0..n {
        for j in 0..m {
            for k in 0..b.len() {
                result[i][j] += a[i][k] * b[k][j];
            }
        }
    }

    result
}

fn matrix_add(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    a.iter()
        .zip(b.iter())
        .map(|(row_a, row_b)| row_a.iter().zip(row_b.iter()).map(|(x, y)| x + y).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bfgs_quadratic() {
        let optimizer = BFGS::new(100, 1e-6);

        // 最小化 f(x,y) = x^2 + y^2
        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];

        let initial = vec![1.0, 1.0];
        let result = optimizer.minimize(&initial, gradient);

        // 应该收敛到原点
        assert!(result[0].abs() < 0.01);
        assert!(result[1].abs() < 0.01);
    }

    #[test]
    fn test_bfgs_rosenbrock() {
        let optimizer = BFGS::new(1000, 1e-6);

        // Rosenbrock 函数：f(x,y) = (1-x)^2 + 100(y-x^2)^2
        let gradient = |x: &[f64]| {
            vec![
                -2.0 * (1.0 - x[0]) - 400.0 * x[0] * (x[1] - x[0] * x[0]),
                200.0 * (x[1] - x[0] * x[0]),
            ]
        };

        let initial = vec![0.0, 0.0];
        let result = optimizer.minimize(&initial, gradient);

        // 应该收敛到 (1, 1)
        assert!((result[0] - 1.0).abs() < 0.1);
        assert!((result[1] - 1.0).abs() < 0.1);
    }

    #[test]
    fn test_vector_operations() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![4.0, 5.0, 6.0];

        assert_eq!(vector_dot(&a, &b), 32.0);
        assert_eq!(vector_add(&a, &b), vec![5.0, 7.0, 9.0]);
        assert_eq!(vector_subtract(&a, &b), vec![-3.0, -3.0, -3.0]);
        assert_eq!(vector_scale(&a, 2.0), vec![2.0, 4.0, 6.0]);
    }

    #[test]
    fn test_bfgs_zero_initial() {
        let optimizer = BFGS::new(100, 1e-6);
        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];

        let initial = vec![0.0, 0.0];
        let result = optimizer.minimize(&initial, gradient);

        // 从最优点开始应该保持不变
        assert!(result[0].abs() < 1e-6);
        assert!(result[1].abs() < 1e-6);
    }

    #[test]
    fn test_bfgs_large_initial() {
        let optimizer = BFGS::new(200, 1e-6);
        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];

        let initial = vec![100.0, 100.0];
        let result = optimizer.minimize(&initial, gradient);

        // 大初始值应该能收敛
        assert!(result[0].abs() < 1.0);
        assert!(result[1].abs() < 1.0);
    }

    #[test]
    fn test_bfgs_anisotropic() {
        let optimizer = BFGS::new(200, 1e-6);

        // 各向异性函数：f = x^2 + 100*y^2
        let gradient = |x: &[f64]| vec![2.0 * x[0], 200.0 * x[1]];

        let initial = vec![1.0, 1.0];
        let result = optimizer.minimize(&initial, gradient);

        // 应该收敛到原点
        assert!(result[0].abs() < 0.01);
        assert!(result[1].abs() < 0.01);
    }

    #[test]
    fn test_bfgs_convergence_rate() {
        let optimizer = BFGS::new(100, 1e-6);
        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];

        let initial = vec![10.0, 10.0];
        let result = optimizer.minimize(&initial, gradient);

        // BFGS 应该快速收敛
        assert!(result[0].abs() < 0.1);
        assert!(result[1].abs() < 0.1);
    }

    #[test]
    fn test_bfgs_3d() {
        let optimizer = BFGS::new(100, 1e-6);

        // 3D 二次函数
        let gradient = |x: &[f64]| vec![2.0 * x[0], 4.0 * x[1], 6.0 * x[2]];

        let initial = vec![1.0, 1.0, 1.0];
        let result = optimizer.minimize(&initial, gradient);

        assert!(result[0].abs() < 0.01);
        assert!(result[1].abs() < 0.01);
        assert!(result[2].abs() < 0.01);
    }

    #[test]
    fn test_bfgs_beale_function() {
        let optimizer = BFGS::new(500, 1e-6);

        // Beale 函数：f(x,y) = (1.5 - x + xy)^2 + (2.25 - x + xy^2)^2 + (2.625 - x + xy^3)^2
        let gradient = |x: &[f64]| {
            let t1 = 1.5 - x[0] + x[0] * x[1];
            let t2 = 2.25 - x[0] + x[0] * x[1] * x[1];
            let t3 = 2.625 - x[0] + x[0] * x[1] * x[1] * x[1];

            vec![
                2.0 * t1 * (-1.0 + x[1])
                    + 2.0 * t2 * (-1.0 + x[1] * x[1])
                    + 2.0 * t3 * (-1.0 + x[1] * x[1] * x[1]),
                2.0 * t1 * x[0]
                    + 2.0 * t2 * x[0] * 2.0 * x[1]
                    + 2.0 * t3 * x[0] * 3.0 * x[1] * x[1],
            ]
        };

        let initial = vec![1.0, 1.0];
        let result = optimizer.minimize(&initial, gradient);

        // Beale 函数最小值在 (3, 0.5)
        assert!((result[0] - 3.0).abs() < 0.5);
        assert!((result[1] - 0.5).abs() < 0.5);
    }

    #[test]
    fn test_bfgs_booth_function() {
        let optimizer = BFGS::new(200, 1e-6);

        // Booth 函数：f(x,y) = (x + 2y - 7)^2 + (2x + y - 5)^2
        let gradient = |x: &[f64]| {
            vec![
                2.0 * (x[0] + 2.0 * x[1] - 7.0) + 4.0 * (2.0 * x[0] + x[1] - 5.0),
                4.0 * (x[0] + 2.0 * x[1] - 7.0) + 2.0 * (2.0 * x[0] + x[1] - 5.0),
            ]
        };

        let initial = vec![0.0, 0.0];
        let result = optimizer.minimize(&initial, gradient);

        // Booth 函数最小值在 (1, 3)
        assert!((result[0] - 1.0).abs() < 0.1);
        assert!((result[1] - 3.0).abs() < 0.1);
    }

    #[test]
    fn test_bfgs_max_iterations() {
        let optimizer = BFGS::new(5, 1e-6); // 很少的迭代次数

        // 使用 Rosenbrock 函数，更难优化
        let gradient = |x: &[f64]| {
            vec![
                -400.0 * x[0] * (x[1] - x[0] * x[0]) - 2.0 * (1.0 - x[0]),
                200.0 * (x[1] - x[0] * x[0]),
            ]
        };
        let initial = vec![0.0, 0.0];
        let result = optimizer.minimize(&initial, gradient);

        // 应该在最大迭代次数后停止，未完全收敛到 (1, 1)
        let dist = ((result[0] - 1.0).powi(2) + (result[1] - 1.0).powi(2)).sqrt();
        assert!(dist > 0.1); // 未完全收敛
        assert!(dist < 1.5); // 但有进展
    }

    #[test]
    fn test_bfgs_tolerance() {
        let optimizer_loose = BFGS::new(200, 1e-3);
        let optimizer_tight = BFGS::new(200, 1e-8);

        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];
        let initial = vec![1.0, 1.0];

        let result_loose = optimizer_loose.minimize(&initial, gradient);
        let result_tight = optimizer_tight.minimize(&initial, gradient);

        let norm_loose =
            (result_loose[0] * result_loose[0] + result_loose[1] * result_loose[1]).sqrt();
        let norm_tight =
            (result_tight[0] * result_tight[0] + result_tight[1] * result_tight[1]).sqrt();

        // 严格容差应该更接近最优解
        assert!(norm_tight <= norm_loose);
    }

    #[test]
    fn test_matrix_operations() {
        let a = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let b = vec![vec![5.0, 6.0], vec![7.0, 8.0]];

        let result = matrix_add(&a, &b);
        assert_eq!(result[0][0], 6.0);
        assert_eq!(result[1][1], 12.0);

        let result = matrix_multiply(&a, &b);
        assert_eq!(result[0][0], 19.0); // 1*5 + 2*7
        assert_eq!(result[1][1], 50.0); // 3*6 + 4*8
    }

    #[test]
    fn test_bfgs_single_dimension() {
        let optimizer = BFGS::new(100, 1e-6);
        let gradient = |x: &[f64]| vec![2.0 * x[0]];
        let initial = vec![5.0];
        let result = optimizer.minimize(&initial, gradient);
        assert!(result[0].abs() < 0.01);
    }

    #[test]
    fn test_bfgs_negative_initial() {
        let optimizer = BFGS::new(100, 1e-6);
        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];
        let initial = vec![-10.0, -10.0];
        let result = optimizer.minimize(&initial, gradient);
        assert!(result[0].abs() < 0.1);
        assert!(result[1].abs() < 0.1);
    }

    #[test]
    fn test_bfgs_mixed_signs() {
        let optimizer = BFGS::new(100, 1e-6);
        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];
        let initial = vec![10.0, -10.0];
        let result = optimizer.minimize(&initial, gradient);
        assert!(result[0].abs() < 0.1);
        assert!(result[1].abs() < 0.1);
    }

    #[test]
    fn test_bfgs_very_small_tolerance() {
        let optimizer = BFGS::new(500, 1e-12);
        let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];
        let initial = vec![1.0, 1.0];
        let result = optimizer.minimize(&initial, gradient);
        assert!(result[0].abs() < 1e-6);
        assert!(result[1].abs() < 1e-6);
    }

    #[test]
    fn test_vector_norm() {
        let v = vec![3.0, 4.0];
        let norm = (vector_dot(&v, &v)).sqrt();
        assert!((norm - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_vector_zero() {
        let zero = vec![0.0, 0.0, 0.0];
        assert_eq!(vector_dot(&zero, &zero), 0.0);
        assert_eq!(vector_scale(&zero, 5.0), vec![0.0, 0.0, 0.0]);
    }
}
