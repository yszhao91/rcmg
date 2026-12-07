//! 通用数值雅可比矩阵计算
//!
//! 提供基于有限差分的雅可比矩阵数值计算方法，用于：
//! - 约束求解器
//! - 优化算法
//! - 逆运动学
//! - 非线性方程组求解

#![allow(clippy::needless_range_loop)]

use rcmg_core::FloatScalar;

/// 通用数值雅可比矩阵
///
/// 使用有限差分方法计算任意函数的雅可比矩阵。
///
/// # 类型参数
///
/// - `T`: 标量类型（f32 或 f64）
/// - `M`: 输出维度（函数返回值的维度）
/// - `N`: 输入维度（函数参数的维度）
///
/// # 示例
///
/// ```
/// use rcmg_linalg::numerical_jacobian::NumericalJacobian;
///
/// // 定义一个简单的函数 f(x, y) = [x^2 + y, x * y]
/// let f = |x: &[f64; 2]| -> [f64; 2] {
///     [x[0] * x[0] + x[1], x[0] * x[1]]
/// };
///
/// let x = [2.0, 3.0];
/// let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 1e-8);
///
/// // 雅可比矩阵应该是：
/// // [ 2*x[0],  1.0 ]   [ 4.0, 1.0 ]
/// // [ x[1],   x[0] ] = [ 3.0, 2.0 ]
/// ```
#[derive(Debug, Clone)]
pub struct NumericalJacobian<T: FloatScalar, const M: usize, const N: usize> {
    /// 雅可比矩阵（M 行 N 列）
    /// `matrix[i][j]` = ∂f_i/∂x_j
    matrix: [[T; N]; M],
}

impl<T: FloatScalar, const M: usize, const N: usize> NumericalJacobian<T, M, N> {
    /// 使用前向差分计算雅可比矩阵
    ///
    /// 前向差分公式：∂f_i/∂x_j ≈ (f(x + ε*e_j) - f(x)) / ε
    ///
    /// # 参数
    ///
    /// - `f`: 函数 f: R^N → R^M
    /// - `x`: 计算点
    /// - `epsilon`: 差分步长（建议 1e-8 for f64, 1e-5 for f32）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::numerical_jacobian::NumericalJacobian;
    ///
    /// let f = |x: &[f64; 2]| -> [f64; 2] {
    ///     [x[0] * x[0], x[0] * x[1]]
    /// };
    ///
    /// let x = [2.0, 3.0];
    /// let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 1e-8);
    /// ```
    pub fn compute_forward<F>(f: F, x: &[T; N], epsilon: T) -> Self
    where
        F: Fn(&[T; N]) -> [T; M],
    {
        let f0 = f(x);
        let mut matrix = [[T::ZERO; N]; M];

        // 对每个输入变量计算偏导数
        for j in 0..N {
            // 构造 x + ε*e_j
            let mut x_plus = *x;
            x_plus[j] = x_plus[j] + epsilon;

            // 计算 f(x + ε*e_j)
            let f_plus = f(&x_plus);

            // 计算偏导数：(f(x + ε) - f(x)) / ε
            for i in 0..M {
                matrix[i][j] = (f_plus[i] - f0[i]) / epsilon;
            }
        }

        Self { matrix }
    }

    /// 使用中心差分计算雅可比矩阵（更精确）
    ///
    /// 中心差分公式：∂f_i/∂x_j ≈ (f(x + ε*e_j) - f(x - ε*e_j)) / (2ε)
    ///
    /// 中心差分比前向差分精度更高（O(ε²) vs O(ε)），但需要计算两倍的函数值。
    ///
    /// # 参数
    ///
    /// - `f`: 函数 f: R^N → R^M
    /// - `x`: 计算点
    /// - `epsilon`: 差分步长（建议 1e-6 for f64, 1e-4 for f32）
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::numerical_jacobian::NumericalJacobian;
    ///
    /// let f = |x: &[f64; 2]| -> [f64; 2] {
    ///     [x[0] * x[0], x[0] * x[1]]
    /// };
    ///
    /// let x = [2.0, 3.0];
    /// let jac = NumericalJacobian::<f64, 2, 2>::compute_central(f, &x, 1e-6);
    /// ```
    pub fn compute_central<F>(f: F, x: &[T; N], epsilon: T) -> Self
    where
        F: Fn(&[T; N]) -> [T; M],
    {
        let mut matrix = [[T::ZERO; N]; M];
        let two = T::from_f32(2.0);

        // 对每个输入变量计算偏导数
        for j in 0..N {
            // 构造 x + ε*e_j 和 x - ε*e_j
            let mut x_plus = *x;
            let mut x_minus = *x;
            x_plus[j] = x_plus[j] + epsilon;
            x_minus[j] = x_minus[j] - epsilon;

            // 计算 f(x + ε*e_j) 和 f(x - ε*e_j)
            let f_plus = f(&x_plus);
            let f_minus = f(&x_minus);

            // 计算偏导数：(f(x + ε) - f(x - ε)) / (2ε)
            for i in 0..M {
                matrix[i][j] = (f_plus[i] - f_minus[i]) / (two * epsilon);
            }
        }

        Self { matrix }
    }

    /// 获取雅可比矩阵
    ///
    /// 返回 M×N 矩阵，其中 `matrix[i][j]` = ∂f_i/∂x_j
    #[inline]
    pub fn matrix(&self) -> &[[T; N]; M] {
        &self.matrix
    }

    /// 获取矩阵的某一行
    #[inline]
    pub fn row(&self, i: usize) -> &[T; N] {
        &self.matrix[i]
    }

    /// 获取矩阵的某个元素
    #[inline]
    pub fn get(&self, i: usize, j: usize) -> T {
        self.matrix[i][j]
    }

    /// 计算雅可比矩阵的转置
    ///
    /// 返回 N×M 矩阵
    pub fn transpose(&self) -> NumericalJacobian<T, N, M> {
        let mut transposed = [[T::ZERO; M]; N];
        for i in 0..M {
            for j in 0..N {
                transposed[j][i] = self.matrix[i][j];
            }
        }
        NumericalJacobian { matrix: transposed }
    }

    /// 计算 J^T * J（用于最小二乘问题）
    ///
    /// 返回 N×N 对称矩阵，常用于 Gauss-Newton 方法。
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::numerical_jacobian::NumericalJacobian;
    ///
    /// let f = |x: &[f64; 2]| -> [f64; 3] {
    ///     [x[0] + x[1], x[0] - x[1], x[0] * x[1]]
    /// };
    ///
    /// let x = [1.0, 2.0];
    /// let jac = NumericalJacobian::<f64, 3, 2>::compute_central(f, &x, 1e-6);
    /// let jtj = jac.jtj();
    /// ```
    pub fn jtj(&self) -> [[T; N]; N] {
        let mut result = [[T::ZERO; N]; N];

        // J^T * J 的计算：result[i][j] = Σ_k J[k][i] * J[k][j]
        for i in 0..N {
            for j in 0..N {
                let mut sum = T::ZERO;
                for k in 0..M {
                    sum = sum + self.matrix[k][i] * self.matrix[k][j];
                }
                result[i][j] = sum;
            }
        }

        result
    }

    /// 计算 J^T * r（用于最小二乘问题）
    ///
    /// 其中 r 是残差向量（M 维）。
    ///
    /// # 参数
    ///
    /// - `residual`: 残差向量 r ∈ R^M
    ///
    /// # 返回
    ///
    /// 梯度向量 g = J^T * r ∈ R^N
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::numerical_jacobian::NumericalJacobian;
    ///
    /// let f = |x: &[f64; 2]| -> [f64; 3] {
    ///     [x[0] + x[1], x[0] - x[1], x[0] * x[1]]
    /// };
    ///
    /// let x = [1.0, 2.0];
    /// let jac = NumericalJacobian::<f64, 3, 2>::compute_central(f, &x, 1e-6);
    /// let residual = [0.1, -0.2, 0.3];
    /// let gradient = jac.jtr(&residual);
    /// ```
    pub fn jtr(&self, residual: &[T; M]) -> [T; N] {
        let mut result = [T::ZERO; N];

        // J^T * r 的计算：result[j] = Σ_i J[i][j] * r[i]
        for j in 0..N {
            let mut sum = T::ZERO;
            for i in 0..M {
                sum = sum + self.matrix[i][j] * residual[i];
            }
            result[j] = sum;
        }

        result
    }

    /// 计算雅可比矩阵与向量的乘积 J * v
    ///
    /// # 参数
    ///
    /// - `v`: 输入向量 v ∈ R^N
    ///
    /// # 返回
    ///
    /// 结果向量 J * v ∈ R^M
    pub fn mul_vec(&self, v: &[T; N]) -> [T; M] {
        let mut result = [T::ZERO; M];

        for i in 0..M {
            let mut sum = T::ZERO;
            for j in 0..N {
                sum = sum + self.matrix[i][j] * v[j];
            }
            result[i] = sum;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_forward_difference_linear() {
        // 测试线性函数 f(x, y) = [2x + 3y, x - y]
        // 雅可比矩阵应该是常数：[[2, 3], [1, -1]]
        let f = |x: &[f64; 2]| -> [f64; 2] { [2.0 * x[0] + 3.0 * x[1], x[0] - x[1]] };

        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 1e-8);

        assert!((jac.get(0, 0) - 2.0).abs() < 1e-6);
        assert!((jac.get(0, 1) - 3.0).abs() < 1e-6);
        assert!((jac.get(1, 0) - 1.0).abs() < 1e-6);
        assert!((jac.get(1, 1) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_central_difference_quadratic() {
        // 测试二次函数 f(x, y) = [x^2, x*y]
        // 在 (2, 3) 处的雅可比矩阵：[[4, 0], [3, 2]]
        let f = |x: &[f64; 2]| -> [f64; 2] { [x[0] * x[0], x[0] * x[1]] };

        let x = [2.0, 3.0];
        let jac = NumericalJacobian::<f64, 2, 2>::compute_central(f, &x, 1e-6);

        assert!((jac.get(0, 0) - 4.0).abs() < 1e-6);
        assert!((jac.get(0, 1) - 0.0).abs() < 1e-6);
        assert!((jac.get(1, 0) - 3.0).abs() < 1e-6);
        assert!((jac.get(1, 1) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_transpose() {
        let f = |x: &[f64; 2]| -> [f64; 3] { [x[0], x[1], x[0] + x[1]] };

        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 3, 2>::compute_forward(f, &x, 1e-8);
        let jac_t = jac.transpose();

        // 验证转置
        for i in 0..3 {
            for j in 0..2 {
                assert!((jac.get(i, j) - jac_t.get(j, i)).abs() < 1e-10);
            }
        }
    }

    #[test]
    fn test_jtj() {
        // 测试 J^T * J 计算
        let f = |x: &[f64; 2]| -> [f64; 2] { [x[0], x[1]] };

        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 1e-8);
        let jtj = jac.jtj();

        // 对于单位矩阵，J^T * J 应该也是单位矩阵
        assert!((jtj[0][0] - 1.0).abs() < 1e-6);
        assert!((jtj[0][1] - 0.0).abs() < 1e-6);
        assert!((jtj[1][0] - 0.0).abs() < 1e-6);
        assert!((jtj[1][1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_jtr() {
        // 测试 J^T * r 计算
        let f = |x: &[f64; 2]| -> [f64; 2] { [2.0 * x[0], 3.0 * x[1]] };

        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 1e-8);
        let residual = [1.0, 1.0];
        let gradient = jac.jtr(&residual);

        // J = [[2, 0], [0, 3]], r = [1, 1]
        // J^T * r = [[2], [3]]
        assert!((gradient[0] - 2.0).abs() < 1e-6);
        assert!((gradient[1] - 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_mul_vec() {
        let f = |x: &[f64; 2]| -> [f64; 2] { [x[0] + x[1], x[0] - x[1]] };

        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 1e-8);
        let v = [1.0, 1.0];
        let result = jac.mul_vec(&v);

        // J = [[1, 1], [1, -1]], v = [1, 1]
        // J * v = [2, 0]
        assert!((result[0] - 2.0).abs() < 1e-6);
        assert!((result[1] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_central_vs_forward_accuracy() {
        // 测试中心差分比前向差分更精确
        let f = |x: &[f64; 1]| -> [f64; 1] {
            [x[0] * x[0] * x[0]] // f(x) = x^3, f'(x) = 3x^2
        };

        let x = [2.0];
        let epsilon = 1e-4;

        let jac_forward = NumericalJacobian::<f64, 1, 1>::compute_forward(f, &x, epsilon);
        let jac_central = NumericalJacobian::<f64, 1, 1>::compute_central(f, &x, epsilon);

        let exact = 12.0; // 3 * 2^2 = 12

        let error_forward = (jac_forward.get(0, 0) - exact).abs();
        let error_central = (jac_central.get(0, 0) - exact).abs();

        // 中心差分应该更精确
        assert!(error_central < error_forward);
        assert!(error_central < 1e-6);
    }

    #[test]
    fn test_zero_epsilon() {
        let f = |x: &[f64; 2]| -> [f64; 2] { [x[0] + x[1], x[0] * x[1]] };
        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 0.0);
        // 零步长会导致 NaN
        assert!(jac.get(0, 0).is_nan() || jac.get(0, 0).is_infinite());
    }

    #[test]
    fn test_very_small_epsilon() {
        let f = |x: &[f32; 2]| -> [f32; 2] { [x[0] + x[1], x[0] - x[1]] };
        let x = [1.0_f32, 2.0_f32];
        let jac = NumericalJacobian::<f32, 2, 2>::compute_forward(f, &x, 1e-10_f32);
        // 步长太小会导致数值误差
        assert!(jac.get(0, 0).is_finite());
        assert!(jac.get(1, 1).is_finite());
    }

    #[test]
    fn test_constant_function() {
        let f = |_x: &[f64; 3]| -> [f64; 2] { [5.0, -3.0] };
        let x = [1.0, 2.0, 3.0];
        let jac = NumericalJacobian::<f64, 2, 3>::compute_central(f, &x, 1e-6);
        // 常数函数的雅可比矩阵应该是零矩阵
        for i in 0..2 {
            for j in 0..3 {
                assert!(jac.get(i, j).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn test_single_variable() {
        let f = |x: &[f64; 1]| -> [f64; 1] { [x[0] * x[0]] };
        let x = [3.0];
        let jac = NumericalJacobian::<f64, 1, 1>::compute_central(f, &x, 1e-6);
        // f'(x) = 2x, at x=3: f'(3) = 6
        assert!((jac.get(0, 0) - 6.0).abs() < 1e-6);
    }

    #[test]
    fn test_large_dimensions() {
        let f = |x: &[f64; 5]| -> [f64; 5] { [x[0], x[1], x[2], x[3], x[4]] };
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let jac = NumericalJacobian::<f64, 5, 5>::compute_forward(f, &x, 1e-8);
        // 单位矩阵
        for i in 0..5 {
            for j in 0..5 {
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!((jac.get(i, j) - expected).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn test_jtj_symmetry() {
        let f = |x: &[f64; 2]| -> [f64; 3] { [x[0] + x[1], x[0] - x[1], x[0] * x[1]] };
        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 3, 2>::compute_central(f, &x, 1e-6);
        let jtj = jac.jtj();
        // J^T * J 应该是对称矩阵
        assert!((jtj[0][1] - jtj[1][0]).abs() < 1e-10);
    }

    #[test]
    fn test_mul_vec_zero() {
        let f = |x: &[f64; 2]| -> [f64; 2] { [x[0] + x[1], x[0] - x[1]] };
        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 2, 2>::compute_forward(f, &x, 1e-8);
        let v = [0.0, 0.0];
        let result = jac.mul_vec(&v);
        assert!(result[0].abs() < 1e-10);
        assert!(result[1].abs() < 1e-10);
    }

    #[test]
    fn test_jtr_zero_residual() {
        let f = |x: &[f64; 2]| -> [f64; 3] { [x[0], x[1], x[0] + x[1]] };
        let x = [1.0, 2.0];
        let jac = NumericalJacobian::<f64, 3, 2>::compute_central(f, &x, 1e-6);
        let residual = [0.0, 0.0, 0.0];
        let gradient = jac.jtr(&residual);
        assert!(gradient[0].abs() < 1e-10);
        assert!(gradient[1].abs() < 1e-10);
    }
}
