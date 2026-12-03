//! # RCMG Robot - 机器人运动学与动力学
//!
//! 提供机器人运动学、动力学、路径规划和控制算法。
//!
//! ## 功能模块
//!
//! - **kinematics**: 正向运动学（FK）和逆向运动学（IK）
//! - **dynamics**: 多体动力学（拉格朗日方程、牛顿-欧拉方程）
//! - **jacobian**: 雅可比矩阵计算和奇异点检测
//! - **planning**: 路径规划算法（RRT、RRT*）
//!
//! ## 示例
//!
//! ```
//! use rcmg_robot::kinematics::{Joint, JointType, KinematicChain};
//! use rcmg_core::XYZ;
//!
//! // 创建 2 自由度机械臂
//! let mut chain = KinematicChain::new();
//! chain.add_joint(Joint::new(JointType::Revolute, XYZ::new(0.0, 0.0, 1.0), 1.0));
//! chain.add_joint(Joint::new(JointType::Revolute, XYZ::new(0.0, 0.0, 1.0), 1.0));
//!
//! // 正向运动学
//! let angles = vec![0.5, 0.3];
//! let end_effector = chain.forward_kinematics(&angles);
//! ```

#![cfg_attr(not(test), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod dynamics;
pub mod jacobian;
pub mod kinematics;
pub mod planning;

pub use dynamics::{LagrangianDynamics, RigidBodyDynamics};
pub use jacobian::RobotJacobian;
pub use kinematics::{Joint, JointType, KinematicChain};
pub use planning::{PlannerConfig, RRTPlanner, RRTStarPlanner};

// 向后兼容：重新导出旧的 Jacobian 别名
#[allow(deprecated)]
pub use jacobian::Jacobian;
