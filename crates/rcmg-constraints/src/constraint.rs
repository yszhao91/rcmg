//! 统一的约束表示
//!
//! 提供支持多体、优先级、软约束的通用约束结构

use rcmg_core::{Quat, XYZ};

/// 约束类型
#[derive(Debug, Clone, PartialEq)]
pub enum ConstraintType {
    /// 关节约束（运动学）
    Joint {
        /// 关节类型
        joint_type: crate::kinematic::JointType,
        /// 锚点 A（局部空间）
        anchor_a: XYZ<f32>,
        /// 锚点 B（局部空间）
        anchor_b: XYZ<f32>,
        /// 参考方向 A
        ref_orientation_a: Quat<f32>,
        /// 参考方向 B
        ref_orientation_b: Quat<f32>,
    },

    /// 接触约束（碰撞响应）
    Contact {
        /// 接触点
        contact: crate::contact::ContactPoint,
        /// 恢复系数
        restitution: f32,
        /// 摩擦系数
        friction: f32,
    },

    /// 几何约束（CAD 装配）
    Geometric {
        /// 几何约束类型
        constraint: crate::geometric::GeometricConstraint,
    },

    /// 自定义约束（用户定义）
    Custom {
        /// 约束名称
        name: String,
        /// 约束自由度数量
        dof: usize,
    },
}

/// 统一的约束结构
///
/// 支持多体、优先级、软约束
#[derive(Debug, Clone)]
pub struct Constraint {
    /// 约束 ID（唯一标识）
    pub id: u64,

    /// 约束类型
    pub constraint_type: ConstraintType,

    /// 涉及的刚体索引列表（支持多体）
    pub body_indices: Vec<usize>,

    /// 约束优先级（0-255，数值越大优先级越高）
    pub priority: u8,

    /// 是否为软约束
    pub is_soft: bool,

    /// 软约束刚度（仅当 is_soft=true 时有效）
    pub stiffness: f32,

    /// 软约束阻尼（仅当 is_soft=true 时有效）
    pub damping: f32,

    /// 是否启用
    pub enabled: bool,

    /// 约束力上限（0.0 = 无限制）
    pub max_force: f32,
}

impl Constraint {
    /// 创建新的约束
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_constraints::constraint::{Constraint, ConstraintType};
    /// use rcmg_constraints::kinematic::JointType;
    /// use rcmg_core::{XYZ, Quat};
    ///
    /// let constraint = Constraint::new(
    ///     1,
    ///     ConstraintType::Joint {
    ///         joint_type: JointType::Hinge {
    ///             axis: XYZ::new(0.0, 1.0, 0.0),
    ///             angle_limits: None,
    ///         },
    ///         anchor_a: XYZ::ZERO,
    ///         anchor_b: XYZ::ZERO,
    ///         ref_orientation_a: Quat::IDENTITY,
    ///         ref_orientation_b: Quat::IDENTITY,
    ///     },
    ///     vec![0, 1],
    /// );
    /// ```
    pub fn new(id: u64, constraint_type: ConstraintType, body_indices: Vec<usize>) -> Self {
        Self {
            id,
            constraint_type,
            body_indices,
            priority: 128, // 默认中等优先级
            is_soft: false,
            stiffness: 1.0,
            damping: 0.1,
            enabled: true,
            max_force: 0.0, // 无限制
        }
    }

    /// 创建硬约束（默认配置）
    pub fn hard(id: u64, constraint_type: ConstraintType, body_indices: Vec<usize>) -> Self {
        Self::new(id, constraint_type, body_indices)
    }

    /// 创建软约束
    pub fn soft(
        id: u64,
        constraint_type: ConstraintType,
        body_indices: Vec<usize>,
        stiffness: f32,
        damping: f32,
    ) -> Self {
        Self {
            id,
            constraint_type,
            body_indices,
            priority: 128,
            is_soft: true,
            stiffness,
            damping,
            enabled: true,
            max_force: 0.0,
        }
    }

    /// 设置优先级
    pub fn with_priority(mut self, priority: u8) -> Self {
        self.priority = priority;
        self
    }

    /// 设置力上限
    pub fn with_max_force(mut self, max_force: f32) -> Self {
        self.max_force = max_force;
        self
    }

    /// 获取涉及的刚体数量
    pub fn body_count(&self) -> usize {
        self.body_indices.len()
    }

    /// 检查是否为 2 体约束
    pub fn is_binary(&self) -> bool {
        self.body_indices.len() == 2
    }

    /// 检查是否为多体约束
    pub fn is_multibody(&self) -> bool {
        self.body_indices.len() > 2
    }

    /// 获取约束的自由度数量
    pub fn constrained_dof(&self) -> usize {
        match &self.constraint_type {
            ConstraintType::Joint { joint_type, .. } => {
                use crate::kinematic::JointType;
                match joint_type {
                    JointType::Hinge { .. } => 5,
                    JointType::Prismatic { .. } => 5,
                    JointType::BallSocket { .. } => 3,
                    JointType::Fixed => 6,
                }
            }
            ConstraintType::Contact { .. } => 1,   // 法向约束
            ConstraintType::Geometric { .. } => 1, // 单个几何约束
            ConstraintType::Custom { dof, .. } => *dof,
        }
    }
}

/// 约束求解器配置
#[derive(Debug, Clone)]
pub struct SolverConfig {
    /// 最大迭代次数
    pub max_iterations: usize,

    /// 松弛因子（0.0-2.0，通常 1.0-1.5）
    pub relaxation: f32,

    /// 收敛容差
    pub tolerance: f32,

    /// 是否启用分层求解（按优先级）
    pub use_priority_layers: bool,

    /// 是否启用预处理
    pub use_preprocessing: bool,

    /// 是否启用 SIMD 优化
    pub use_simd: bool,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            max_iterations: 10,
            relaxation: 1.0,
            tolerance: 1e-6,
            use_priority_layers: true,
            use_preprocessing: true,
            use_simd: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinematic::JointType;

    #[test]
    fn test_constraint_creation() {
        let constraint = Constraint::new(
            1,
            ConstraintType::Joint {
                joint_type: JointType::Fixed,
                anchor_a: XYZ::ZERO,
                anchor_b: XYZ::ZERO,
                ref_orientation_a: Quat::IDENTITY,
                ref_orientation_b: Quat::IDENTITY,
            },
            vec![0, 1],
        );

        assert_eq!(constraint.id, 1);
        assert_eq!(constraint.body_count(), 2);
        assert!(constraint.is_binary());
        assert!(!constraint.is_multibody());
        assert_eq!(constraint.constrained_dof(), 6);
    }

    #[test]
    fn test_soft_constraint() {
        let constraint = Constraint::soft(
            2,
            ConstraintType::Joint {
                joint_type: JointType::Hinge {
                    axis: XYZ::new(0.0, 1.0, 0.0),
                    angle_limits: None,
                },
                anchor_a: XYZ::ZERO,
                anchor_b: XYZ::ZERO,
                ref_orientation_a: Quat::IDENTITY,
                ref_orientation_b: Quat::IDENTITY,
            },
            vec![0, 1],
            0.8,
            0.2,
        );

        assert!(constraint.is_soft);
        assert_eq!(constraint.stiffness, 0.8);
        assert_eq!(constraint.damping, 0.2);
    }

    #[test]
    fn test_multibody_constraint() {
        let constraint = Constraint::new(
            3,
            ConstraintType::Custom {
                name: "chain".to_string(),
                dof: 3,
            },
            vec![0, 1, 2, 3],
        );

        assert_eq!(constraint.body_count(), 4);
        assert!(!constraint.is_binary());
        assert!(constraint.is_multibody());
    }

    #[test]
    fn test_priority_setting() {
        let constraint = Constraint::new(
            4,
            ConstraintType::Custom {
                name: "test".to_string(),
                dof: 1,
            },
            vec![0, 1],
        )
        .with_priority(200)
        .with_max_force(1000.0);

        assert_eq!(constraint.priority, 200);
        assert_eq!(constraint.max_force, 1000.0);
    }

    #[test]
    fn test_solver_config_default() {
        let config = SolverConfig::default();
        assert_eq!(config.max_iterations, 10);
        assert_eq!(config.relaxation, 1.0);
        assert!(config.use_priority_layers);
    }
}
