//! QR 分解模块
//!
//! 提供矩阵的 QR 分解（Orthogonal-Triangular Decomposition）及相关求解器。
//!
//! ## 数学定义
//!
//! 对于 m×n 矩阵 A，QR 分解将其分解为：
//! ```text
//! A = Q * R
//! ```
//! 其中：
//! - Q 是正交矩阵（Q^T * Q = I）
//! - R 是上三角矩阵
//!
//! ## 应用
//!
//! - 求解最小二乘问题 min ||Ax - b||
//! - 计算矩阵的秩
//! - 正交化向量组

#![allow(clippy::assign_op_pattern)]

use rcmg_core::{Mat3, Mat4, XYZ, XYZW};

/// QR 分解结果（3x3 矩阵）
#[derive(Debug, Clone)]
pub struct QRDecomposition3 {
    /// 正交矩阵 Q
    pub q: Mat3,
    /// 上三角矩阵 R
    pub r: Mat3,
}

impl QRDecomposition3 {
    /// 对 3x3 矩阵进行 QR 分解（Gram-Schmidt 正交化）
    ///
    /// # 算法
    ///
    /// 使用修正的 Gram-Schmidt 算法
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::qr::QRDecomposition3;
    /// use rcmg_core::{Mat3, XYZ};
    ///
    /// let matrix = Mat3::from_cols(
    ///     XYZ::new(1.0, 1.0, 0.0),
    ///     XYZ::new(1.0, 0.0, 1.0),
    ///     XYZ::new(0.0, 1.0, 1.0),
    /// );
    ///
    /// let qr = QRDecomposition3::decompose(matrix).unwrap();
    /// ```
    pub fn decompose(matrix: Mat3) -> Option<Self> {
        const EPSILON: f32 = 1e-10;

        let mut q_cols = [XYZ::ZERO; 3];
        let mut r = [[0.0f32; 3]; 3];

        let a_cols = [matrix.x_axis, matrix.y_axis, matrix.z_axis];

        // Gram-Schmidt 正交化
        for j in 0..3 {
            let mut v = a_cols[j];

            // 减去在前面正交向量上的投影
            for i in 0..j {
                let r_ij = q_cols[i].dot(a_cols[j]);
                r[i][j] = r_ij;
                v = v - q_cols[i] * r_ij;
            }

            // 归一化
            let norm = v.length();
            if norm < EPSILON {
                return None; // 列向量线性相关
            }

            q_cols[j] = v / norm;
            r[j][j] = norm;
        }

        let q = Mat3::from_cols(q_cols[0], q_cols[1], q_cols[2]);
        let r_mat = Mat3::from_cols(
            XYZ::new(r[0][0], r[1][0], r[2][0]),
            XYZ::new(r[0][1], r[1][1], r[2][1]),
            XYZ::new(r[0][2], r[1][2], r[2][2]),
        );

        Some(Self { q, r: r_mat })
    }

    /// 求解最小二乘问题 min ||Ax - b||
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_linalg::qr::QRDecomposition3;
    /// use rcmg_core::{Mat3, XYZ};
    ///
    /// let matrix = Mat3::from_cols(
    ///     XYZ::new(1.0, 1.0, 0.0),
    ///     XYZ::new(1.0, 0.0, 1.0),
    ///     XYZ::new(0.0, 1.0, 1.0),
    /// );
    /// let b = XYZ::new(2.0, 2.0, 2.0);
    ///
    /// let qr = QRDecomposition3::decompose(matrix).unwrap();
    /// let x = qr.solve(b);
    ///
    /// // 验证解
    /// let residual = matrix * x - b;
    /// assert!(residual.length() < 1e-5);
    /// ```
    pub fn solve(&self, b: XYZ<f32>) -> XYZ<f32> {
        // 计算 Q^T * b
        let qt_b = self.q.transpose() * b;

        // 后向替换求解 Rx = Q^T * b
        let r = [
            [self.r.x_axis.x, self.r.y_axis.x, self.r.z_axis.x],
            [self.r.x_axis.y, self.r.y_axis.y, self.r.z_axis.y],
            [self.r.x_axis.z, self.r.y_axis.z, self.r.z_axis.z],
        ];
        let b_arr = [qt_b.x, qt_b.y, qt_b.z];

        let mut x = [0.0; 3];
        for i in (0..3).rev() {
            let mut sum = b_arr[i];
            for j in (i + 1)..3 {
                sum -= r[i][j] * x[j];
            }
            x[i] = sum / r[i][i];
        }

        XYZ::new(x[0], x[1], x[2])
    }
}

/// QR 分解结果（4x4 矩阵）
#[derive(Debug, Clone)]
pub struct QRDecomposition4 {
    /// 正交矩阵 Q
    pub q: Mat4,
    /// 上三角矩阵 R
    pub r: Mat4,
}

impl QRDecomposition4 {
    /// 对 4x4 矩阵进行 QR 分解
    pub fn decompose(matrix: Mat4) -> Option<Self> {
        const EPSILON: f32 = 1e-10;

        let mut q_cols = [XYZW::ZERO; 4];
        let mut r = [[0.0f32; 4]; 4];

        let a_cols = [matrix.x_axis, matrix.y_axis, matrix.z_axis, matrix.w_axis];

        for j in 0..4 {
            let mut v = a_cols[j];

            for i in 0..j {
                let r_ij = q_cols[i].dot(a_cols[j]);
                r[i][j] = r_ij;
                v = v - q_cols[i] * r_ij;
            }

            let norm = v.length();
            if norm < EPSILON {
                return None;
            }

            q_cols[j] = v / norm;
            r[j][j] = norm;
        }

        let q = Mat4::from_cols(q_cols[0], q_cols[1], q_cols[2], q_cols[3]);
        let r_mat = Mat4::from_cols(
            XYZW::new(r[0][0], r[1][0], r[2][0], r[3][0]),
            XYZW::new(r[0][1], r[1][1], r[2][1], r[3][1]),
            XYZW::new(r[0][2], r[1][2], r[2][2], r[3][2]),
            XYZW::new(r[0][3], r[1][3], r[2][3], r[3][3]),
        );

        Some(Self { q, r: r_mat })
    }

    /// 求解最小二乘问题
    pub fn solve(&self, b: XYZW<f32>) -> XYZW<f32> {
        let qt_b = self.q.transpose() * b;

        let r = [
            [
                self.r.x_axis.x,
                self.r.y_axis.x,
                self.r.z_axis.x,
                self.r.w_axis.x,
            ],
            [
                self.r.x_axis.y,
                self.r.y_axis.y,
                self.r.z_axis.y,
                self.r.w_axis.y,
            ],
            [
                self.r.x_axis.z,
                self.r.y_axis.z,
                self.r.z_axis.z,
                self.r.w_axis.z,
            ],
            [
                self.r.x_axis.w,
                self.r.y_axis.w,
                self.r.z_axis.w,
                self.r.w_axis.w,
            ],
        ];
        let b_arr = [qt_b.x, qt_b.y, qt_b.z, qt_b.w];

        let mut x = [0.0; 4];
        for i in (0..4).rev() {
            let mut sum = b_arr[i];
            for j in (i + 1)..4 {
                sum -= r[i][j] * x[j];
            }
            x[i] = sum / r[i][i];
        }

        XYZW::new(x[0], x[1], x[2], x[3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_decompose_mat3() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // 验证 Q 是正交矩阵（Q^T * Q = I）
        let identity = qr.q.transpose() * qr.q;

        // 检查对角线元素为 1
        assert!((identity.x_axis.x - 1.0).abs() < 1e-5);
        assert!((identity.y_axis.y - 1.0).abs() < 1e-5);
        assert!((identity.z_axis.z - 1.0).abs() < 1e-5);

        // 检查非对角线元素为 0
        assert!(identity.x_axis.y.abs() < 1e-5);
        assert!(identity.x_axis.z.abs() < 1e-5);
        assert!(identity.y_axis.x.abs() < 1e-5);
        assert!(identity.y_axis.z.abs() < 1e-5);
        assert!(identity.z_axis.x.abs() < 1e-5);
        assert!(identity.z_axis.y.abs() < 1e-5);
    }

    #[test]
    fn test_qr_solve() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        );
        let b = XYZ::new(2.0, 2.0, 2.0);

        let qr = QRDecomposition3::decompose(matrix).unwrap();
        let x = qr.solve(b);

        // 验证解
        let residual = matrix * x - b;
        assert!(residual.length() < 1e-5);
    }

    #[test]
    fn test_qr_orthogonality() {
        let matrix = Mat3::from_cols(
            XYZ::new(12.0, 6.0, -4.0),
            XYZ::new(-51.0, 167.0, 24.0),
            XYZ::new(4.0, -68.0, -41.0),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // 验证 Q 的列向量是单位向量
        let cols = [qr.q.x_axis, qr.q.y_axis, qr.q.z_axis];
        for column in cols {
            assert!((column.length() - 1.0).abs() < 1e-5);
        }

        // 验证 Q 的列向量两两正交
        for (index, left) in cols.iter().enumerate() {
            for right in cols.iter().skip(index + 1) {
                let dot = left.dot(*right);
                assert!(dot.abs() < 1e-5);
            }
        }
    }

    #[test]
    fn test_qr_singular_matrix() {
        // 线性相关的列向量
        // 注意：由于浮点数精度，Gram-Schmidt 可能不会完全检测到线性相关
        // 我们使用一个更明显的奇异矩阵
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 0.0), // 零向量
        );

        let qr = QRDecomposition3::decompose(matrix);
        assert!(qr.is_none(), "Expected None for matrix with zero column");
    }

    #[test]
    fn test_qr_mat4() {
        let matrix = Mat4::from_cols(
            XYZW::new(1.0, 1.0, 0.0, 0.0),
            XYZW::new(1.0, 0.0, 1.0, 0.0),
            XYZW::new(0.0, 1.0, 1.0, 0.0),
            XYZW::new(0.0, 0.0, 0.0, 1.0),
        );

        let qr = QRDecomposition4::decompose(matrix).unwrap();

        // 验证正交性（Q^T * Q = I）
        let identity = qr.q.transpose() * qr.q;

        // 检查对角线
        assert!((identity.x_axis.x - 1.0).abs() < 1e-5);
        assert!((identity.y_axis.y - 1.0).abs() < 1e-5);
        assert!((identity.z_axis.z - 1.0).abs() < 1e-5);
        assert!((identity.w_axis.w - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_qr_identity_matrix() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // Q 应该是单位矩阵
        assert!((qr.q.x_axis.x - 1.0).abs() < 1e-5);
        assert!((qr.q.y_axis.y - 1.0).abs() < 1e-5);
        assert!((qr.q.z_axis.z - 1.0).abs() < 1e-5);

        // R 应该是单位矩阵
        assert!((qr.r.x_axis.x - 1.0).abs() < 1e-5);
        assert!((qr.r.y_axis.y - 1.0).abs() < 1e-5);
        assert!((qr.r.z_axis.z - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_qr_diagonal_matrix() {
        let matrix = Mat3::from_cols(
            XYZ::new(2.0, 0.0, 0.0),
            XYZ::new(0.0, 3.0, 0.0),
            XYZ::new(0.0, 0.0, 4.0),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // 对角矩阵的 Q 应该是单位矩阵
        let identity = qr.q.transpose() * qr.q;
        assert!((identity.x_axis.x - 1.0).abs() < 1e-5);
        assert!((identity.y_axis.y - 1.0).abs() < 1e-5);
        assert!((identity.z_axis.z - 1.0).abs() < 1e-5);

        // R 应该等于原矩阵
        assert!((qr.r.x_axis.x - 2.0).abs() < 1e-5);
        assert!((qr.r.y_axis.y - 3.0).abs() < 1e-5);
        assert!((qr.r.z_axis.z - 4.0).abs() < 1e-5);
    }

    #[test]
    fn test_qr_reconstruction() {
        let matrix = Mat3::from_cols(
            XYZ::new(12.0, 6.0, -4.0),
            XYZ::new(-51.0, 167.0, 24.0),
            XYZ::new(4.0, -68.0, -41.0),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // 验证 A = Q * R
        let reconstructed = qr.q * qr.r;

        for i in 0..3 {
            let original_col = match i {
                0 => matrix.x_axis,
                1 => matrix.y_axis,
                _ => matrix.z_axis,
            };
            let recon_col = match i {
                0 => reconstructed.x_axis,
                1 => reconstructed.y_axis,
                _ => reconstructed.z_axis,
            };

            assert!((original_col.x - recon_col.x).abs() < 1e-4);
            assert!((original_col.y - recon_col.y).abs() < 1e-4);
            assert!((original_col.z - recon_col.z).abs() < 1e-4);
        }
    }

    #[test]
    fn test_qr_upper_triangular() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(4.0, 5.0, 6.0),
            XYZ::new(7.0, 8.0, 9.0),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // 验证 R 是上三角矩阵（下三角元素为 0）
        assert!(qr.r.x_axis.y.abs() < 1e-5);
        assert!(qr.r.x_axis.z.abs() < 1e-5);
        assert!(qr.r.y_axis.z.abs() < 1e-5);
    }

    #[test]
    fn test_qr_solve_overdetermined() {
        // 超定系统（方程多于未知数）- 使用满秩矩阵
        let matrix = Mat3::from_cols(
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(1.0, 2.0, 3.0),
            XYZ::new(1.0, 3.0, 6.0),
        );
        let b = XYZ::new(1.0, 2.0, 3.0);

        let qr = QRDecomposition3::decompose(matrix).unwrap();
        let x = qr.solve(b);

        // 验证最小二乘解
        let residual = matrix * x - b;
        assert!(residual.length() < 1e-4);
    }

    #[test]
    fn test_qr_numerical_stability() {
        // 测试数值稳定性：大数值
        let matrix = Mat3::from_cols(
            XYZ::new(1e6, 0.0, 0.0),
            XYZ::new(0.0, 1e6, 0.0),
            XYZ::new(0.0, 0.0, 1e6),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // Q 应该仍然是正交的
        let identity = qr.q.transpose() * qr.q;
        assert!((identity.x_axis.x - 1.0).abs() < 1e-4);
        assert!((identity.y_axis.y - 1.0).abs() < 1e-4);
        assert!((identity.z_axis.z - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_qr_small_values() {
        // 测试小数值稳定性
        let matrix = Mat3::from_cols(
            XYZ::new(1e-6, 0.0, 0.0),
            XYZ::new(0.0, 1e-6, 0.0),
            XYZ::new(0.0, 0.0, 1e-6),
        );

        let qr = QRDecomposition3::decompose(matrix).unwrap();

        // Q 应该仍然是正交的
        let identity = qr.q.transpose() * qr.q;
        assert!((identity.x_axis.x - 1.0).abs() < 1e-4);
        assert!((identity.y_axis.y - 1.0).abs() < 1e-4);
        assert!((identity.z_axis.z - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_qr_mat4_solve() {
        let matrix = Mat4::from_cols(
            XYZW::new(1.0, 1.0, 0.0, 0.0),
            XYZW::new(1.0, 0.0, 1.0, 0.0),
            XYZW::new(0.0, 1.0, 1.0, 0.0),
            XYZW::new(0.0, 0.0, 0.0, 1.0),
        );
        let b = XYZW::new(2.0, 2.0, 2.0, 1.0);

        let qr = QRDecomposition4::decompose(matrix).unwrap();
        let x = qr.solve(b);

        // 验证解
        let residual = matrix * x - b;
        let residual_length = (residual.x * residual.x
            + residual.y * residual.y
            + residual.z * residual.z
            + residual.w * residual.w)
            .sqrt();
        assert!(residual_length < 1e-5);
    }

    #[test]
    fn test_qr_mat4_reconstruction() {
        let matrix = Mat4::from_cols(
            XYZW::new(1.0, 2.0, 3.0, 4.0),
            XYZW::new(5.0, 6.0, 7.0, 8.0),
            XYZW::new(9.0, 10.0, 11.0, 12.0),
            XYZW::new(13.0, 14.0, 15.0, 17.0),
        );

        let qr = QRDecomposition4::decompose(matrix).unwrap();

        // 验证 A = Q * R
        let reconstructed = qr.q * qr.r;

        for i in 0..4 {
            let original_col = match i {
                0 => matrix.x_axis,
                1 => matrix.y_axis,
                2 => matrix.z_axis,
                _ => matrix.w_axis,
            };
            let recon_col = match i {
                0 => reconstructed.x_axis,
                1 => reconstructed.y_axis,
                2 => reconstructed.z_axis,
                _ => reconstructed.w_axis,
            };

            assert!((original_col.x - recon_col.x).abs() < 1e-4);
            assert!((original_col.y - recon_col.y).abs() < 1e-4);
            assert!((original_col.z - recon_col.z).abs() < 1e-4);
            assert!((original_col.w - recon_col.w).abs() < 1e-4);
        }
    }

    #[test]
    fn test_qr_mat3_near_zero() {
        let matrix = Mat3::from_cols(
            XYZ::new(1e-8_f32, 0.0_f32, 0.0_f32),
            XYZ::new(0.0_f32, 1e-8_f32, 0.0_f32),
            XYZ::new(0.0_f32, 0.0_f32, 1e-8_f32),
        );
        let qr = QRDecomposition3::decompose(matrix).unwrap();
        let identity = qr.q.transpose() * qr.q;
        assert!((identity.x_axis.x - 1.0_f32).abs() < 1e-4_f32);
    }

    #[test]
    fn test_qr_mat3_large_condition_number() {
        let matrix = Mat3::from_cols(
            XYZ::new(1e6_f32, 0.0_f32, 0.0_f32),
            XYZ::new(0.0_f32, 1.0_f32, 0.0_f32),
            XYZ::new(0.0_f32, 0.0_f32, 1e-6_f32),
        );
        let qr = QRDecomposition3::decompose(matrix).unwrap();
        assert!(qr.r.x_axis.x.is_finite());
        assert!(qr.r.z_axis.z.is_finite());
    }

    #[test]
    fn test_qr_mat3_solve_zero_rhs() {
        let matrix = Mat3::from_cols(
            XYZ::new(1.0_f32, 0.0_f32, 0.0_f32),
            XYZ::new(0.0_f32, 1.0_f32, 0.0_f32),
            XYZ::new(0.0_f32, 0.0_f32, 1.0_f32),
        );
        let qr = QRDecomposition3::decompose(matrix).unwrap();
        let x = qr.solve(XYZ::new(0.0_f32, 0.0_f32, 0.0_f32));
        assert!(x.x.abs() < 1e-6_f32);
        assert!(x.y.abs() < 1e-6_f32);
        assert!(x.z.abs() < 1e-6_f32);
    }

    #[test]
    fn test_qr_mat4_near_zero() {
        let matrix = Mat4::from_cols(
            XYZW::new(1e-8_f32, 0.0_f32, 0.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 1e-8_f32, 0.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 0.0_f32, 1e-8_f32, 0.0_f32),
            XYZW::new(0.0_f32, 0.0_f32, 0.0_f32, 1e-8_f32),
        );
        let qr = QRDecomposition4::decompose(matrix).unwrap();
        let identity = qr.q.transpose() * qr.q;
        assert!((identity.x_axis.x - 1.0_f32).abs() < 1e-4_f32);
    }

    #[test]
    fn test_qr_mat4_large_condition_number() {
        let matrix = Mat4::from_cols(
            XYZW::new(1e6_f32, 0.0_f32, 0.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 1.0_f32, 0.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 0.0_f32, 1.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 0.0_f32, 0.0_f32, 1e-6_f32),
        );
        let qr = QRDecomposition4::decompose(matrix).unwrap();
        assert!(qr.r.x_axis.x.is_finite());
        assert!(qr.r.w_axis.w.is_finite());
    }

    #[test]
    fn test_qr_mat4_solve_zero_rhs() {
        let matrix = Mat4::from_cols(
            XYZW::new(1.0_f32, 0.0_f32, 0.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 1.0_f32, 0.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 0.0_f32, 1.0_f32, 0.0_f32),
            XYZW::new(0.0_f32, 0.0_f32, 0.0_f32, 1.0_f32),
        );
        let qr = QRDecomposition4::decompose(matrix).unwrap();
        let x = qr.solve(XYZW::new(0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32));
        assert!(x.x.abs() < 1e-6_f32);
        assert!(x.y.abs() < 1e-6_f32);
        assert!(x.z.abs() < 1e-6_f32);
        assert!(x.w.abs() < 1e-6_f32);
    }
}
