//! LU 分解模块
//!
//! 提供矩阵的 LU 分解（Lower-Upper Decomposition）及相关求解器。
//!
//! ## 数学定义
//!
//! 对于方阵 A，LU 分解将其分解为：
//! ```text
//! A = P * L * U
//! ```
//! 其中：
//! - P 是置换矩阵（用于部分主元选择）
//! - L 是下三角矩阵（对角线为 1）
//! - U 是上三角矩阵
//!
//! ## 应用
//!
//! - 求解线性方程组 Ax = b
//! - 计算矩阵行列式
//! - 计算矩阵的逆

#![allow(clippy::needless_range_loop)]

use rcmg_core::{Mat3, Mat4, XYZ, XYZW};

/// LU 分解结果（3x3 矩阵）
#[derive(Debug, Clone)]
pub struct LUDecomposition3 {
    /// 合并存储的 L 和 U 矩阵（L 的对角线为 1，不存储）
    lu: [[f32; 3]; 3],
    /// 置换向量（记录行交换）
    permutation: [usize; 3],
    /// 行交换次数（用于计算行列式符号）
    swap_count: usize,
}

impl LUDecomposition3 {
    /// 对 3x3 矩阵进行 LU 分解（带部分主元选择）
    ///
    /// # 算法
    ///
    /// 使用 Doolittle 算法 + 部分主元选择
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::lu::LUDecomposition3;
    /// use rcmg_core::{Mat3, XYZ};
    ///
    /// let matrix = Mat3::from_cols(
    ///     XYZ::new(2.0, 4.0, 8.0),
    ///     XYZ::new(1.0, 3.0, 7.0),
    ///     XYZ::new(1.0, 3.0, 9.0),
    /// );
    ///
    /// let lu = LUDecomposition3::decompose(matrix).unwrap();
    /// let det = lu.determinant();
    /// assert!((det.abs() - 4.0).abs() < 1e-5);
    /// ```
    pub fn decompose(matrix: Mat3) -> Option<Self> {
        // 转换为行主序数组以便操作
        let mut lu = [
            [matrix.x_axis.x, matrix.y_axis.x, matrix.z_axis.x],
            [matrix.x_axis.y, matrix.y_axis.y, matrix.z_axis.y],
            [matrix.x_axis.z, matrix.y_axis.z, matrix.z_axis.z],
        ];
        let mut permutation = [0, 1, 2];
        let mut swap_count = 0;

        const EPSILON: f32 = 1e-10;

        // 对每一列进行消元
        for k in 0..3 {
            // 部分主元选择
            let mut max_row = k;
            let mut max_val = lu[k][k].abs();

            for i in (k + 1)..3 {
                let val = lu[i][k].abs();
                if val > max_val {
                    max_val = val;
                    max_row = i;
                }
            }

            if max_val < EPSILON {
                return None; // 奇异矩阵
            }

            // 交换行
            if max_row != k {
                lu.swap(k, max_row);
                permutation.swap(k, max_row);
                swap_count += 1;
            }

            // 消元
            let pivot = lu[k][k];
            for i in (k + 1)..3 {
                let factor = lu[i][k] / pivot;
                lu[i][k] = factor; // 存储 L 的元素

                for j in (k + 1)..3 {
                    lu[i][j] -= factor * lu[k][j];
                }
            }
        }

        Some(Self {
            lu,
            permutation,
            swap_count,
        })
    }

    /// 求解线性方程组 Ax = b
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::lu::LUDecomposition3;
    /// use rcmg_core::{Mat3, XYZ};
    ///
    /// let matrix = Mat3::from_cols(
    ///     XYZ::new(2.0, 4.0, 8.0),
    ///     XYZ::new(1.0, 3.0, 7.0),
    ///     XYZ::new(1.0, 3.0, 9.0),
    /// );
    /// let b = XYZ::new(4.0, 10.0, 24.0);
    ///
    /// let lu = LUDecomposition3::decompose(matrix).unwrap();
    /// let x = lu.solve(b);
    ///
    /// // 验证：Ax ≈ b
    /// let result = matrix * x;
    /// assert!((result.x - b.x).abs() < 1e-5);
    /// assert!((result.y - b.y).abs() < 1e-5);
    /// assert!((result.z - b.z).abs() < 1e-5);
    /// ```
    pub fn solve(&self, b: XYZ<f32>) -> XYZ<f32> {
        let b_arr = [b.x, b.y, b.z];

        // 应用置换
        let pb = [
            b_arr[self.permutation[0]],
            b_arr[self.permutation[1]],
            b_arr[self.permutation[2]],
        ];

        // 前向替换：Ly = Pb
        let mut y = [0.0; 3];
        for i in 0..3 {
            let mut sum = pb[i];
            for j in 0..i {
                sum -= self.lu[i][j] * y[j];
            }
            y[i] = sum; // L 的对角线为 1
        }

        // 后向替换：Ux = y
        let mut x = [0.0; 3];
        for i in (0..3).rev() {
            let mut sum = y[i];
            for j in (i + 1)..3 {
                sum -= self.lu[i][j] * x[j];
            }
            x[i] = sum / self.lu[i][i];
        }

        XYZ::new(x[0], x[1], x[2])
    }

    /// 计算矩阵的行列式
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::lu::LUDecomposition3;
    /// use rcmg_core::{Mat3, XYZ};
    ///
    /// let matrix = Mat3::from_cols(
    ///     XYZ::new(1.0, 0.0, 5.0),
    ///     XYZ::new(2.0, 1.0, 6.0),
    ///     XYZ::new(3.0, 4.0, 0.0),
    /// );
    ///
    /// let lu = LUDecomposition3::decompose(matrix).unwrap();
    /// let det = lu.determinant();
    /// assert!((det - 1.0).abs() < 1e-5);
    /// ```
    pub fn determinant(&self) -> f32 {
        let mut det = self.lu[0][0] * self.lu[1][1] * self.lu[2][2];

        // 考虑行交换的符号
        if self.swap_count % 2 == 1 {
            det = -det;
        }

        det
    }
}

/// LU 分解结果（4x4 矩阵）
#[derive(Debug, Clone)]
pub struct LUDecomposition4 {
    lu: [[f32; 4]; 4],
    permutation: [usize; 4],
    swap_count: usize,
}

impl LUDecomposition4 {
    /// 对 4x4 矩阵进行 LU 分解
    pub fn decompose(matrix: Mat4) -> Option<Self> {
        let mut lu = [
            [
                matrix.x_axis.x,
                matrix.y_axis.x,
                matrix.z_axis.x,
                matrix.w_axis.x,
            ],
            [
                matrix.x_axis.y,
                matrix.y_axis.y,
                matrix.z_axis.y,
                matrix.w_axis.y,
            ],
            [
                matrix.x_axis.z,
                matrix.y_axis.z,
                matrix.z_axis.z,
                matrix.w_axis.z,
            ],
            [
                matrix.x_axis.w,
                matrix.y_axis.w,
                matrix.z_axis.w,
                matrix.w_axis.w,
            ],
        ];
        let mut permutation = [0, 1, 2, 3];
        let mut swap_count = 0;

        const EPSILON: f32 = 1e-10;

        for k in 0..4 {
            let mut max_row = k;
            let mut max_val = lu[k][k].abs();

            for i in (k + 1)..4 {
                let val = lu[i][k].abs();
                if val > max_val {
                    max_val = val;
                    max_row = i;
                }
            }

            if max_val < EPSILON {
                return None;
            }

            if max_row != k {
                lu.swap(k, max_row);
                permutation.swap(k, max_row);
                swap_count += 1;
            }

            let pivot = lu[k][k];
            for i in (k + 1)..4 {
                let factor = lu[i][k] / pivot;
                lu[i][k] = factor;

                for j in (k + 1)..4 {
                    lu[i][j] -= factor * lu[k][j];
                }
            }
        }

        Some(Self {
            lu,
            permutation,
            swap_count,
        })
    }

    /// 求解线性方程组
    pub fn solve(&self, b: XYZW<f32>) -> XYZW<f32> {
        let b_arr = [b.x, b.y, b.z, b.w];

        let pb = [
            b_arr[self.permutation[0]],
            b_arr[self.permutation[1]],
            b_arr[self.permutation[2]],
            b_arr[self.permutation[3]],
        ];

        let mut y = [0.0; 4];
        for i in 0..4 {
            let mut sum = pb[i];
            for j in 0..i {
                sum -= self.lu[i][j] * y[j];
            }
            y[i] = sum;
        }

        let mut x = [0.0; 4];
        for i in (0..4).rev() {
            let mut sum = y[i];
            for j in (i + 1)..4 {
                sum -= self.lu[i][j] * x[j];
            }
            x[i] = sum / self.lu[i][i];
        }

        XYZW::new(x[0], x[1], x[2], x[3])
    }

    /// 计算行列式
    pub fn determinant(&self) -> f32 {
        let mut det = self.lu[0][0] * self.lu[1][1] * self.lu[2][2] * self.lu[3][3];

        if self.swap_count % 2 == 1 {
            det = -det;
        }

        det
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lu_decompose_mat3() {
        // 矩阵：
        // [2  1  1]
        // [4  3  3]
        // [8  7  9]
        let matrix = Mat3::from_cols(
            XYZ::new(2.0, 4.0, 8.0), // 第一列
            XYZ::new(1.0, 3.0, 7.0), // 第二列
            XYZ::new(1.0, 3.0, 9.0), // 第三列
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();

        // 手动计算行列式：2*(3*9-3*7) - 1*(4*9-3*8) + 1*(4*7-3*8) = 2*6 - 12 + 4 = 4
        assert!((det.abs() - 4.0).abs() < 1e-5, "det = {}", det);
    }

    #[test]
    fn test_lu_solve_mat3() {
        let matrix = Mat3::from_cols(
            XYZ::new(2.0, 4.0, 8.0),
            XYZ::new(1.0, 3.0, 7.0),
            XYZ::new(1.0, 3.0, 9.0),
        );
        let b = XYZ::new(4.0, 10.0, 24.0);

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let x = lu.solve(b);

        let result = matrix * x;
        assert!((result.x - b.x).abs() < 1e-5);
        assert!((result.y - b.y).abs() < 1e-5);
        assert!((result.z - b.z).abs() < 1e-5);
    }

    #[test]
    fn test_lu_determinant() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 0.0, 5.0),
            XYZ::new(2.0, 1.0, 6.0),
            XYZ::new(3.0, 4.0, 0.0),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!((det - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_lu_singular_matrix() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(2.0, 4.0, 6.0),
            XYZ::new(3.0, 6.0, 9.0),
        );

        let lu = LUDecomposition3::decompose(matrix);
        assert!(lu.is_none());
    }

    #[test]
    fn test_lu_mat4() {
        let matrix = Mat4::from_cols(
            XYZW::new(2.0, 1.0, 1.0, 0.0),
            XYZW::new(4.0, 3.0, 3.0, 1.0),
            XYZW::new(8.0, 7.0, 9.0, 5.0),
            XYZW::new(6.0, 7.0, 9.0, 8.0),
        );

        let lu = LUDecomposition4::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!(det.abs() > 1e-5);
    }

    // 边界条件测试
    #[test]
    fn test_lu_identity_matrix() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!((det - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_lu_diagonal_matrix() {
        let matrix = Mat3::from_cols(
            XYZ::new(2.0, 0.0, 0.0),
            XYZ::new(0.0, 3.0, 0.0),
            XYZ::new(0.0, 0.0, 4.0),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!((det - 24.0).abs() < 1e-5); // 2 * 3 * 4 = 24
    }

    #[test]
    fn test_lu_near_singular_matrix() {
        // 接近奇异但不是奇异的矩阵（条件数很大）
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1e-8),
        );

        let lu = LUDecomposition3::decompose(matrix);
        assert!(lu.is_some());
        let det = lu.unwrap().determinant();
        assert!(det.abs() < 1e-6); // 接近 0 但不是 0
        assert!(det.abs() > 1e-10); // 不完全是 0
    }

    #[test]
    fn test_lu_negative_determinant() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, -1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!((det + 1.0).abs() < 1e-5); // det = -1
    }

    #[test]
    fn test_lu_large_values() {
        // 测试大数值稳定性
        let matrix = Mat3::from_cols(
            XYZ::new(1e6, 0.0, 0.0),
            XYZ::new(0.0, 1e6, 0.0),
            XYZ::new(0.0, 0.0, 1e6),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!((det - 1e18).abs() / 1e18 < 1e-3); // 相对误差
    }

    #[test]
    fn test_lu_small_values() {
        // 测试小数值稳定性
        let matrix = Mat3::from_cols(
            XYZ::new(1e-6, 0.0, 0.0),
            XYZ::new(0.0, 1e-6, 0.0),
            XYZ::new(0.0, 0.0, 1e-6),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!((det - 1e-18).abs() / 1e-18 < 1e-3);
    }

    #[test]
    fn test_lu_mixed_scale() {
        // 测试混合尺度矩阵
        let matrix = Mat3::from_cols(
            XYZ::new(1e6, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1e-6),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let det = lu.determinant();
        assert!((det - 1.0).abs() < 1e-3);
    }

    #[test]
    fn test_lu_solve_identity() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );
        let b = XYZ::new(1.0, 2.0, 3.0);

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let x = lu.solve(b);

        assert!((x.x - 1.0).abs() < 1e-5);
        assert!((x.y - 2.0).abs() < 1e-5);
        assert!((x.z - 3.0).abs() < 1e-5);
    }

    #[test]
    fn test_lu_solve_multiple_rhs() {
        let matrix = Mat3::from_cols(
            XYZ::new(2.0, 4.0, 8.0),
            XYZ::new(1.0, 3.0, 7.0),
            XYZ::new(1.0, 3.0, 9.0),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();

        // 测试多个右侧向量
        let b1 = XYZ::new(1.0, 0.0, 0.0);
        let x1 = lu.solve(b1);
        let result1 = matrix * x1;
        assert!((result1.x - b1.x).abs() < 1e-5);
        assert!((result1.y - b1.y).abs() < 1e-5);
        assert!((result1.z - b1.z).abs() < 1e-5);

        let b2 = XYZ::new(0.0, 1.0, 0.0);
        let x2 = lu.solve(b2);
        let result2 = matrix * x2;
        assert!((result2.x - b2.x).abs() < 1e-5);
        assert!((result2.y - b2.y).abs() < 1e-5);
        assert!((result2.z - b2.z).abs() < 1e-5);
    }

    #[test]
    fn test_lu_mat4_solve() {
        let matrix = Mat4::from_cols(
            XYZW::new(2.0, 1.0, 1.0, 0.0),
            XYZW::new(4.0, 3.0, 3.0, 1.0),
            XYZW::new(8.0, 7.0, 9.0, 5.0),
            XYZW::new(6.0, 7.0, 9.0, 8.0),
        );
        let b = XYZW::new(1.0, 2.0, 3.0, 4.0);

        let lu = LUDecomposition4::decompose(matrix).unwrap();
        let x = lu.solve(b);

        let result = matrix * x;
        assert!((result.x - b.x).abs() < 1e-4);
        assert!((result.y - b.y).abs() < 1e-4);
        assert!((result.z - b.z).abs() < 1e-4);
        assert!((result.w - b.w).abs() < 1e-4);
    }

    #[test]
    fn test_lu_mat4_singular() {
        let matrix = Mat4::from_cols(
            XYZW::new(1.0, 2.0, 3.0, 4.0),
            XYZW::new(2.0, 4.0, 6.0, 8.0),
            XYZW::new(3.0, 6.0, 9.0, 12.0),
            XYZW::new(4.0, 8.0, 12.0, 16.0),
        );

        let lu = LUDecomposition4::decompose(matrix);
        assert!(lu.is_none());
    }

    #[test]
    fn test_lu_permutation_correctness() {
        // 测试需要行交换的矩阵
        let matrix = Mat3::from_cols(
            XYZ::new(0.0, 1.0, 2.0),
            XYZ::new(1.0, 0.0, 3.0),
            XYZ::new(2.0, 3.0, 0.0),
        );

        let lu = LUDecomposition3::decompose(matrix).unwrap();
        let b = XYZ::new(1.0, 2.0, 3.0);
        let x = lu.solve(b);

        let result = matrix * x;
        assert!((result.x - b.x).abs() < 1e-5);
        assert!((result.y - b.y).abs() < 1e-5);
        assert!((result.z - b.z).abs() < 1e-5);
    }
}
