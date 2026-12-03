//! # rcmg-autonomous
//!
//! 自动驾驶算法库，提供感知、定位、规划、控制四大核心模块。
//!
//! ## 模块结构
//!
//! - `perception`: 感知模块（点云分割、目标检测、地面检测）
//! - `localization`: 定位模块（NDT 配准、SLAM 基础）
//! - `planning`: 规划模块（路径搜索、轨迹规划）
//! - `control`: 控制模块（MPC、PID、纯跟踪）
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
