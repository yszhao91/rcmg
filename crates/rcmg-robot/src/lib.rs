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
//!
//! // 创建 2 自由度机械臂
//! let mut chain = KinematicChain::new();
//! // 显式DH的a字段定义连杆长度m；Joint::new的长度元数据不会自动设置DH。
//! chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
//! chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
//!
//! // 正向运动学
//! let position = chain.end_effector_position(&[0.0, 0.0]);
//! assert_eq!(position.x, 2.0);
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
