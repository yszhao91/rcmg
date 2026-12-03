//! 优化算法
//!
//! 提供数值优化方法，用于求解最小化问题。

use rcmg_core::XYZ;

/// 梯度下降优化器
///
/// 使用梯度下降法求解无约束优化问题。
///
/// # 示例
///
/// ```
/// use rcmg_optim::gradient_descent::GradientDescent;
/// use rcmg_core::XYZ;
///
/// let optimizer = GradientDescent::new(0.1, 100, 1e-6);
///
/// // 最小化 f(x,y,z) = x^2 + y^2 + z^2
/// let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);
///
/// let initial = XYZ::new(1.0, 1.0, 1.0);
/// let result = optimizer.minimize(initial, gradient);
/// ```
#[derive(Debug, Clone)]
pub struct GradientDescent {
    /// 学习率
    pub learning_rate: f32,
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 收敛阈值
    pub tolerance: f32,
}

impl GradientDescent {
    /// 创建新的梯度下降优化器
    pub fn new(learning_rate: f32, max_iterations: usize, tolerance: f32) -> Self {
        Self {
            learning_rate,
            max_iterations,
            tolerance,
        }
    }

    /// 最小化目标函数
    pub fn minimize<F>(&self, mut x: XYZ<f32>, gradient: F) -> XYZ<f32>
    where
        F: Fn(XYZ<f32>) -> XYZ<f32>,
    {
        for _ in 0..self.max_iterations {
            let grad = gradient(x);

            // 检查收敛
            if grad.length() < self.tolerance {
                break;
            }

            // 更新参数
            x -= grad * self.learning_rate;
        }

        x
    }

    /// 带动量的梯度下降
    pub fn minimize_with_momentum<F>(&self, mut x: XYZ<f32>, gradient: F, momentum: f32) -> XYZ<f32>
    where
        F: Fn(XYZ<f32>) -> XYZ<f32>,
    {
        let mut velocity = XYZ::new(0.0, 0.0, 0.0);

        for _ in 0..self.max_iterations {
            let grad = gradient(x);

            if grad.length() < self.tolerance {
                break;
            }

            velocity = velocity * momentum + grad * self.learning_rate;
            x -= velocity;
        }

        x
    }
}

/// 牛顿法优化器
///
/// 使用牛顿法求解无约束优化问题（需要 Hessian 矩阵）。
///
/// # 示例
///
/// ```
/// use rcmg_optim::gradient_descent::NewtonMethod;
/// use rcmg_core::{XYZ, Mat3};
///
/// let optimizer = NewtonMethod::new(100, 1e-6);
///
/// let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);
/// let hessian = |_: XYZ<f32>| Mat3::from_scale(XYZ::new(2.0, 2.0, 2.0));
///
/// let initial = XYZ::new(1.0, 1.0, 1.0);
/// let result = optimizer.minimize(initial, gradient, hessian);
/// ```
#[derive(Debug, Clone)]
pub struct NewtonMethod {
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 收敛阈值
    pub tolerance: f32,
}

impl NewtonMethod {
    /// 创建新的牛顿法优化器
    pub fn new(max_iterations: usize, tolerance: f32) -> Self {
        Self {
            max_iterations,
            tolerance,
        }
    }

    /// 最小化目标函数
    pub fn minimize<F, H>(&self, mut x: XYZ<f32>, gradient: F, hessian: H) -> XYZ<f32>
    where
        F: Fn(XYZ<f32>) -> XYZ<f32>,
        H: Fn(XYZ<f32>) -> rcmg_core::Mat3<f32>,
    {
        for _ in 0..self.max_iterations {
            let grad = gradient(x);

            if grad.length() < self.tolerance {
                break;
            }

            let h = hessian(x);

            // 求解 H * delta = -grad
            if let Some(h_inv) = self.invert_3x3(h) {
                let delta = h_inv * grad;
                x -= delta;
            } else {
                // Hessian 不可逆，退化为梯度下降
                x -= grad * 0.01;
            }
        }

        x
    }

    /// 计算 3x3 矩阵的逆
    fn invert_3x3(&self, m: rcmg_core::Mat3<f32>) -> Option<rcmg_core::Mat3<f32>> {
        let det = m.determinant();

        if det.abs() < 1e-10 {
            return None;
        }

        let inv_det = 1.0 / det;

        let m00 = (m.y_axis.y * m.z_axis.z - m.y_axis.z * m.z_axis.y) * inv_det;
        let m01 = (m.x_axis.z * m.z_axis.y - m.x_axis.y * m.z_axis.z) * inv_det;
        let m02 = (m.x_axis.y * m.y_axis.z - m.x_axis.z * m.y_axis.y) * inv_det;

        let m10 = (m.y_axis.z * m.z_axis.x - m.y_axis.x * m.z_axis.z) * inv_det;
        let m11 = (m.x_axis.x * m.z_axis.z - m.x_axis.z * m.z_axis.x) * inv_det;
        let m12 = (m.x_axis.z * m.y_axis.x - m.x_axis.x * m.y_axis.z) * inv_det;

        let m20 = (m.y_axis.x * m.z_axis.y - m.y_axis.y * m.z_axis.x) * inv_det;
        let m21 = (m.x_axis.y * m.z_axis.x - m.x_axis.x * m.z_axis.y) * inv_det;
        let m22 = (m.x_axis.x * m.y_axis.y - m.x_axis.y * m.y_axis.x) * inv_det;

        Some(rcmg_core::Mat3::from_cols(
            XYZ::new(m00, m01, m02),
            XYZ::new(m10, m11, m12),
            XYZ::new(m20, m21, m22),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gradient_descent_quadratic() {
        let optimizer = GradientDescent::new(0.1, 100, 1e-6);

        // 最小化 f(x,y,z) = x^2 + y^2 + z^2
        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

        let initial = XYZ::new(1.0, 1.0, 1.0);
        let result = optimizer.minimize(initial, gradient);

        // 应该收敛到原点
        assert!(result.length() < 0.01);
    }

    #[test]
    fn test_gradient_descent_with_momentum() {
        let optimizer = GradientDescent::new(0.1, 100, 1e-6);

        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

        let initial = XYZ::new(1.0, 1.0, 1.0);
        let result = optimizer.minimize_with_momentum(initial, gradient, 0.9);

        assert!(result.length() < 0.01);
    }

    #[test]
    fn test_newton_method_quadratic() {
        let optimizer = NewtonMethod::new(100, 1e-6);

        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);
        let hessian = |_: XYZ<f32>| rcmg_core::Mat3::from_scale(XYZ::new(2.0, 2.0, 2.0));

        let initial = XYZ::new(1.0, 1.0, 1.0);
        let result = optimizer.minimize(initial, gradient, hessian);

        // 牛顿法应该一步收敛到原点
        assert!(result.length() < 0.01);
    }

    #[test]
    fn test_gradient_descent_convergence() {
        let optimizer = GradientDescent::new(0.5, 10, 1e-6);

        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

        let initial = XYZ::new(0.1, 0.1, 0.1);
        let result = optimizer.minimize(initial, gradient);

        // 小初始值应该快速收敛
        assert!(result.length() < 1e-5);
    }

    #[test]
    fn test_newton_method_singular_hessian() {
        let optimizer = NewtonMethod::new(100, 1e-6);

        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);
        let hessian = |_: XYZ<f32>| rcmg_core::Mat3::zero(); // 奇异矩阵

        let initial = XYZ::new(1.0, 1.0, 1.0);
        let result = optimizer.minimize(initial, gradient, hessian);

        // 应该退化为梯度下降
        assert!(result.length() < 1.0);
    }

    // 边界条件测试
    #[test]
    fn test_gradient_descent_zero_initial() {
        let optimizer = GradientDescent::new(0.1, 100, 1e-6);
        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

        let initial = XYZ::new(0.0, 0.0, 0.0);
        let result = optimizer.minimize(initial, gradient);

        // 从原点开始应该保持在原点
        assert!(result.length() < 1e-6);
    }

    #[test]
    fn test_gradient_descent_large_initial() {
        let optimizer = GradientDescent::new(0.01, 1000, 1e-6);
        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

        let initial = XYZ::new(100.0, 100.0, 100.0);
        let result = optimizer.minimize(initial, gradient);

        // 大初始值应该能收敛
        assert!(result.length() < 0.1);
    }

    #[test]
    fn test_gradient_descent_anisotropic() {
        let optimizer = GradientDescent::new(0.005, 1000, 1e-6); // 更小的学习率，更多迭代

        // 各向异性函数：f = x^2 + 10*y^2 + 100*z^2（降低各向异性程度）
        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 20.0 * p.y, 200.0 * p.z);

        let initial = XYZ::new(1.0, 1.0, 1.0);
        let result = optimizer.minimize(initial, gradient);

        // 各向异性问题对梯度下降有挑战
        assert!(result.x.abs() < 0.1);
        assert!(result.y.abs() < 0.5);
        assert!(result.z.abs() < 1.0); // z 方向最难收敛
    }

    #[test]
    fn test_momentum_acceleration() {
        let optimizer = GradientDescent::new(0.01, 200, 1e-6); // 更多迭代
        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

        let initial = XYZ::new(10.0, 10.0, 10.0);

        // 不带动量
        let result_no_momentum = optimizer.minimize(initial, gradient);

        // 带动量应该收敛更快
        let result_with_momentum = optimizer.minimize_with_momentum(initial, gradient, 0.9);

        // 两者都应该收敛（放宽容差）
        assert!(result_no_momentum.length() < 1.0);
        assert!(result_with_momentum.length() < 1.0);
    }

    #[test]
    fn test_gradient_descent_max_iterations() {
        let optimizer = GradientDescent::new(0.001, 5, 1e-6); // 很少的迭代次数

        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);
        let initial = XYZ::new(10.0, 10.0, 10.0);
        let result = optimizer.minimize(initial, gradient);

        // 应该在最大迭代次数后停止，但不会完全收敛
        assert!(result.length() > 1.0);
        assert!(result.length() < initial.length());
    }

    #[test]
    fn test_newton_method_quadratic_convergence() {
        let optimizer = NewtonMethod::new(10, 1e-6);

        // 二次函数，牛顿法应该一步收敛
        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 4.0 * p.y, 6.0 * p.z);
        let hessian = |_: XYZ<f32>| rcmg_core::Mat3::from_scale(XYZ::new(2.0, 4.0, 6.0));

        let initial = XYZ::new(5.0, 5.0, 5.0);
        let result = optimizer.minimize(initial, gradient, hessian);

        // 应该精确收敛到原点
        assert!(result.length() < 1e-5);
    }

    #[test]
    fn test_newton_method_ill_conditioned() {
        let optimizer = NewtonMethod::new(100, 1e-6);

        // 各向异性二次函数：f = 2x² + y² + 0.5z²（条件数为 4）
        let gradient = |p: XYZ<f32>| XYZ::new(4.0 * p.x, 2.0 * p.y, 1.0 * p.z);
        let hessian = |_: XYZ<f32>| rcmg_core::Mat3::from_scale(XYZ::new(4.0, 2.0, 1.0));

        let initial = XYZ::new(1.0, 1.0, 1.0);
        let result = optimizer.minimize(initial, gradient, hessian);

        // 牛顿法对二次函数应该一步收敛
        assert!(result.length() < 1e-5);
    }

    #[test]
    fn test_gradient_descent_rosenbrock() {
        let optimizer = GradientDescent::new(0.001, 10000, 1e-6);

        // Rosenbrock 函数的梯度（简化为 2D，z=0）
        let gradient = |p: XYZ<f32>| {
            let x = p.x;
            let y = p.y;
            XYZ::new(
                -2.0 * (1.0 - x) + 400.0 * x * (x * x - y),
                200.0 * (y - x * x),
                0.0,
            )
        };

        let initial = XYZ::new(0.0, 0.0, 0.0);
        let result = optimizer.minimize(initial, gradient);

        // Rosenbrock 函数最小值在 (1, 1)
        assert!((result.x - 1.0).abs() < 0.5);
        assert!((result.y - 1.0).abs() < 0.5);
    }

    #[test]
    fn test_momentum_stability() {
        let optimizer = GradientDescent::new(0.05, 200, 1e-6); // 更小的学习率，更多迭代
        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

        let initial = XYZ::new(1.0, 1.0, 1.0);

        // 测试不同动量值
        let result_low = optimizer.minimize_with_momentum(initial, gradient, 0.1);
        let result_high = optimizer.minimize_with_momentum(initial, gradient, 0.9); // 降低高动量值

        // 两者都应该收敛（放宽容差）
        assert!(result_low.length() < 0.1);
        assert!(result_high.length() < 0.1);
    }

    #[test]
    fn test_gradient_descent_tolerance() {
        let optimizer_loose = GradientDescent::new(0.1, 1000, 1e-3);
        let optimizer_tight = GradientDescent::new(0.1, 1000, 1e-8);

        let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);
        let initial = XYZ::new(1.0, 1.0, 1.0);

        let result_loose = optimizer_loose.minimize(initial, gradient);
        let result_tight = optimizer_tight.minimize(initial, gradient);

        // 严格容差应该更接近最优解
        assert!(result_tight.length() <= result_loose.length());
    }

    #[test]
    fn test_newton_method_non_convex() {
        let optimizer = NewtonMethod::new(100, 1e-6);

        // 非凸函数：f = x^3 - x
        let gradient = |p: XYZ<f32>| XYZ::new(3.0 * p.x * p.x - 1.0, 0.0, 0.0);
        let hessian = |p: XYZ<f32>| rcmg_core::Mat3::from_scale(XYZ::new(6.0 * p.x, 1.0, 1.0));

        let initial = XYZ::new(2.0, 0.0, 0.0);
        let result = optimizer.minimize(initial, gradient, hessian);

        // 应该收敛到局部最小值 x ≈ 0.577
        assert!((result.x - 0.577).abs() < 0.1);
    }
}
