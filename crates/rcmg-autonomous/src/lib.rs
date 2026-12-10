//! # rcmg-autonomous
//!
//! 自主导航数据与有限算法；定位和部分控制入口仍有明确简化/占位。
//!
//! ## 模块结构
//!
//! - `perception`: 感知模块（点云分割、目标检测、地面检测）
//! - `localization`: 完整刚体姿态/里程计；ICP/NDT直接调用Algo Owner，无完整SLAM
//! - `planning`: 规划模块（路径搜索、轨迹规划）
//! - `control`: PID、纯跟踪、Stanley；LQR 名称下为比例反馈，无 MPC
//! - `mapping`: 地图模块（高精地图、占用栅格）

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod control;
pub mod localization;
pub mod mapping;
pub mod perception;
pub mod planning;

pub use control::*;
pub use localization::*;
pub use mapping::*;
pub use perception::*;
pub use planning::{AStarPlanner, GridMap, HybridAStarPlanner, TrajectoryPlanner, Waypoint};
