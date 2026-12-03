//! 雅可比矩阵计算
//!
//! 提供机器人雅可比矩阵计算和奇异点检测。
//!
//! ## 关于 Jacobian 类型
//!
//! RCMG 中有多个 Jacobian 类型，用途不同：
//! - [`RobotJacobian`]: 机器人运动学专用（6×n 矩阵）
//! - `rcmg_linalg::Jacobian3`: 通用 3×3 雅可比矩阵
//! - `rcmg_linalg::Jacobian6`: 通用 6×6 雅可比矩阵
//! - `rcmg_constraints::ConstraintJacobian`: 约束求解专用（1×6 向量）

use alloc::vec;
use alloc::vec::Vec;
use rcmg_core::{Mat4, XYZ};

/// 机器人雅可比矩阵（6×n）
///
/// 用于机器人运动学分析，表示关节速度到末端执行器速度的映射。
///
/// ## 结构
/// - 6 行：前 3 行为线速度，后 3 行为角速度
/// - n 列：n 个自由度（关节数量）
///
/// ## 示例
/// ```
/// use rcmg_robot::RobotJacobian;
///
/// let jac = RobotJacobian::new(6);  // 6 自由度机器人
/// assert_eq!(jac.dof(), 6);
/// ```
#[derive(Debug, Clone)]
pub struct RobotJacobian {
    /// 雅可比矩阵数据（6 x n）
    /// 前 3 行：线速度，后 3 行：角速度
    data: Vec<f64>,
    /// 列数（自由度数量）
    cols: usize,
}

/// 向后兼容的类型别名
#[deprecated(
    since = "0.2.0",
    note = "Use RobotJacobian instead. This type has been renamed to avoid confusion with other Jacobian types in RCMG."
)]
pub type Jacobian = RobotJacobian;

impl RobotJacobian {
    /// 创建新的雅可比矩阵
    ///
    /// # 参数
    /// - `dof`: 自由度数量
    pub fn new(dof: usize) -> Self {
        Self {
            data: vec![0.0; 6 * dof],
            cols: dof,
        }
    }

    /// 获取元素
    pub fn get(&self, row: usize, col: usize) -> f64 {
        self.data[row * self.cols + col]
    }

    /// 设置元素
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        self.data[row * self.cols + col] = value;
    }

    /// 获取列数（自由度）
    pub fn dof(&self) -> usize {
        self.cols
    }

    /// 计算行列式（仅适用于方阵）
    pub fn determinant(&self) -> Option<f64> {
        if self.cols != 6 {
            return None;
        }

        // 简化实现：仅支持 6x6 矩阵
        // 实际应用中应使用更高效的算法
        Some(self.compute_det_6x6())
    }

    /// 计算 6x6 矩阵的行列式
    fn compute_det_6x6(&self) -> f64 {
        // 使用 LU 分解计算行列式
        let mut a = self.data.clone();
        let n = 6;
        let mut det = 1.0;

        for i in 0..n {
            // 寻找主元
            let mut max_row = i;
            let mut max_val = a[i * n + i].abs();
            for k in (i + 1)..n {
                let val = a[k * n + i].abs();
                if val > max_val {
                    max_val = val;
                    max_row = k;
                }
            }

            // 交换行
            if max_row != i {
                for j in 0..n {
                    a.swap(i * n + j, max_row * n + j);
                }
                det = -det;
            }

            // 检查奇异性
            if a[i * n + i].abs() < 1e-10 {
                return 0.0;
            }

            det *= a[i * n + i];

            // 消元
            for k in (i + 1)..n {
                let factor = a[k * n + i] / a[i * n + i];
                for j in i..n {
                    a[k * n + j] -= factor * a[i * n + j];
                }
            }
        }

        det
    }

    /// 检测奇异点
    ///
    /// # 返回
    /// - `true`: 处于奇异点
    /// - `false`: 非奇异点
    pub fn is_singular(&self) -> bool {
        if let Some(det) = self.determinant() {
            det.abs() < 1e-6
        } else {
            // 非方阵，使用其他方法检测
            self.compute_manipulability() < 1e-6
        }
    }

    /// 计算可操作度（Manipulability）
    ///
    /// 可操作度衡量机器人在当前配置下的灵活性。
    pub fn compute_manipulability(&self) -> f64 {
        // 计算 J * J^T 的行列式
        let mut jjt = vec![0.0; 36]; // 6x6 矩阵

        for i in 0..6 {
            for j in 0..6 {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum += self.get(i, k) * self.get(j, k);
                }
                jjt[i * 6 + j] = sum;
            }
        }

        // 计算行列式
        let mut det: f64 = 1.0;
        let mut a = jjt;
        let n = 6;

        for i in 0..n {
            if a[i * n + i].abs() < 1e-10 {
                return 0.0;
            }

            det *= a[i * n + i];

            for k in (i + 1)..n {
                let factor = a[k * n + i] / a[i * n + i];
                for j in i..n {
                    a[k * n + j] -= factor * a[i * n + j];
                }
            }
        }

        det.abs().sqrt()
    }

    /// 计算几何雅可比矩阵
    ///
    /// # 参数
    /// - `transforms`: 每个关节的变换矩阵
    /// - `joint_axes`: 关节轴向量
    /// - `end_effector_pos`: 末端执行器位置
    pub fn compute_geometric(
        transforms: &[Mat4<f64>],
        joint_axes: &[XYZ<f64>],
        end_effector_pos: XYZ<f64>,
    ) -> Self {
        let dof = transforms.len();
        let mut jacobian = RobotJacobian::new(dof);

        for i in 0..dof {
            // 获取关节位置（从变换矩阵的平移部分）
            let joint_pos = XYZ::new(
                transforms[i].w_axis.x,
                transforms[i].w_axis.y,
                transforms[i].w_axis.z,
            );

            // 获取关节轴（旋转后）
            let axis = if i == 0 {
                joint_axes[i]
            } else {
                // 应用旋转变换
                let rot = transforms[i - 1];
                XYZ::new(
                    rot.x_axis.x * joint_axes[i].x
                        + rot.y_axis.x * joint_axes[i].y
                        + rot.z_axis.x * joint_axes[i].z,
                    rot.x_axis.y * joint_axes[i].x
                        + rot.y_axis.y * joint_axes[i].y
                        + rot.z_axis.y * joint_axes[i].z,
                    rot.x_axis.z * joint_axes[i].x
                        + rot.y_axis.z * joint_axes[i].y
                        + rot.z_axis.z * joint_axes[i].z,
                )
            };

            // 计算线速度部分：J_v = axis × (end_effector_pos - joint_pos)
            let r = end_effector_pos - joint_pos;
            let jv = axis.cross(r);

            jacobian.set(0, i, jv.x);
            jacobian.set(1, i, jv.y);
            jacobian.set(2, i, jv.z);

            // 角速度部分：J_ω = axis
            jacobian.set(3, i, axis.x);
            jacobian.set(4, i, axis.y);
            jacobian.set(5, i, axis.z);
        }

        jacobian
    }
}

// Trait implementations
use rcmg_linalg::jacobian_trait::JacobianMatrix;

impl JacobianMatrix for RobotJacobian {
    fn rows(&self) -> usize {
        6 // Always 6 rows (3 linear + 3 angular)
    }

    fn cols(&self) -> usize {
        self.cols
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate alloc;
    use alloc::vec;

    #[test]
    fn test_jacobian_creation() {
        let jac = RobotJacobian::new(3);
        assert_eq!(jac.dof(), 3);
        assert_eq!(jac.get(0, 0), 0.0);
    }

    #[test]
    fn test_jacobian_set_get() {
        let mut jac = RobotJacobian::new(2);
        jac.set(0, 1, 3.5);
        assert_eq!(jac.get(0, 1), 3.5);
    }

    #[test]
    fn test_manipulability() {
        let mut jac = RobotJacobian::new(6);

        // 设置单位矩阵
        for i in 0..6 {
            jac.set(i, i, 1.0);
        }

        let manip = jac.compute_manipulability();
        assert!((manip - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_singular_detection() {
        let mut jac = RobotJacobian::new(6);

        // 奇异矩阵（全零）
        assert!(jac.is_singular());

        // 非奇异矩阵
        for i in 0..6 {
            jac.set(i, i, 1.0);
        }
        assert!(!jac.is_singular());
    }

    #[test]
    fn test_determinant() {
        let mut jac = RobotJacobian::new(6);

        // 单位矩阵的行列式应该是 1
        for i in 0..6 {
            jac.set(i, i, 1.0);
        }

        let det = jac.determinant().unwrap();
        assert!((det - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_geometric_jacobian() {
        // 简单的 2 自由度平面机械臂
        let transforms = vec![
            Mat4::from_translation(XYZ::new(1.0, 0.0, 0.0)),
            Mat4::from_translation(XYZ::new(2.0, 0.0, 0.0)),
        ];

        let joint_axes = vec![XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 0.0, 1.0)];

        let end_effector_pos = XYZ::new(2.0, 0.0, 0.0);

        let jac = RobotJacobian::compute_geometric(&transforms, &joint_axes, end_effector_pos);

        assert_eq!(jac.dof(), 2);
        // 验证角速度部分
        assert!((jac.get(5, 0) - 1.0).abs() < 1e-10);
        assert!((jac.get(5, 1) - 1.0).abs() < 1e-10);
    }
}
