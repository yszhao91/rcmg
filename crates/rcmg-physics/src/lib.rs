//! RCMG 自有物理仿真内核
//!
//! 为物理引擎提供数学基础：
//! - 刚体动力学（质量属性、惯性张量、运动状态）
//! - 碰撞体合同与局部/世界包围盒
//! - 基础物理世界（仍以单位球和特例地面为限，生产能力建设中）
//! - 数值积分（欧拉、RK4、Verlet、Symplectic）
//! - 复用 rcmg-constraints 的关节/接触数据和顺序冲量求解

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

// 测试框架在主机上保留世界步进诊断，仅导入日志宏，运行库仍使用 no_std。
#[cfg(all(test, not(feature = "std")))]
#[macro_use(println)]
extern crate std;

/// RCMG 自有碰撞形状合同与包围盒计算。
pub mod collider;
/// 刚体状态、稳定身份和物理事件合同。
pub mod contract;
pub mod integrator;
/// 岛屿分组系统
///
/// 将相互连接的刚体分组；当前 PhysicsWorld 顺序求解各岛，不自带并行调度
pub mod island;
/// 物理材质系统
///
/// 定义物体的物理属性（摩擦系数、恢复系数、密度等）
pub mod material;
pub mod photovoltaic;
pub mod rigidbody;
/// 休眠系统
///
/// 管理刚体的休眠和唤醒状态，优化物理仿真性能
pub mod sleep;
pub mod world;

pub use collider::{
    ColliderError, HeightfieldResolution, HeightfieldScale, PhysicsColliderDescriptor, PhysicsShape,
};
pub use contract::{
    PhysicsContactEvent, PhysicsContactState, RigidBodyDataError, RigidBodyDescriptor, RigidBodyId,
    RigidBodyState, RigidBodyType,
};
pub use integrator::{Integrator, IntegratorType};
pub use island::{Island, IslandBuilder};
pub use material::{MaterialCombineMode, PhysicsMaterial};
pub use rigidbody::RigidBody;
pub use sleep::{SleepConfig, SleepState, SleepTracker};
pub use world::PhysicsWorld;
