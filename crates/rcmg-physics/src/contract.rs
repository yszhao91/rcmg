//! RCMG 权威刚体输入、状态与接触事件合同。
//!
//! RCMG 内部长度用 m、质量用 kg、线速度用 m/s、角速度用 rad/s、时间用 s。
//! Xor、CAD、机器人等宿主只能在所属适配边界映射自己的实体 ID 与作者格式。

use core::fmt;

use rcmg_core::{Quat, XYZ};

use crate::collider::{ColliderError, PhysicsColliderDescriptor};

mod validation;

/// 所属物理世界生命周期内的稳定刚体身份；不暴露后端存储句柄。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RigidBodyId(
    /// 宿主稳定映射的非负整数；跨世界/新会话须重新映射，不是全局作者身份。
    pub u64,
);

/// 刚体的运动约束模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RigidBodyType {
    /// 位姿由作者/场景固定，不受积分移动。
    Static,
    /// 由力、冲量和时间步推进。
    Dynamic,
    /// 由宿主逐步给出目标位姿，速度由目标差分确定。
    Kinematic,
}

/// 当前刚体创建合同；世界配置、关节及多碰撞体等合同另行完善。
#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyDescriptor {
    /// RCMG/宿主边界映射后的稳定身份。
    pub id: RigidBodyId,
    /// 刚体运动类型。
    pub body_type: RigidBodyType,
    /// 世界位置（m）。
    pub position_m: XYZ<f32>,
    /// 世界单位旋转四元数。
    pub rotation: Quat<f32>,
    /// 线速度（m/s）。
    pub linear_velocity_mps: XYZ<f32>,
    /// 角速度（rad/s）。
    pub angular_velocity_radps: XYZ<f32>,
    /// 质量（kg）。
    pub mass_kg: f32,
    /// 世界重力倍率，无量纲且非负；0 表示不受世界重力。
    pub gravity_scale: f32,
    /// 碰撞形状、传感器与接触材质。
    pub collider: PhysicsColliderDescriptor,
}

/// 刚体在某一仿真时刻的规范状态。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidBodyState {
    /// 稳定身份。
    pub id: RigidBodyId,
    /// 世界位置（m）。
    pub position_m: XYZ<f32>,
    /// 世界旋转四元数。
    pub rotation: Quat<f32>,
    /// 线速度（m/s）。
    pub linear_velocity_mps: XYZ<f32>,
    /// 角速度（rad/s）。
    pub angular_velocity_radps: XYZ<f32>,
}

/// 接触对的生命周期状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicsContactState {
    /// 本次仿真首次进入接触或触发重叠。
    Started,
    /// 本次仿真结束接触或触发重叠。
    Stopped,
}

/// RCMG 物理世界发布的接触或传感器事件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicsContactEvent {
    /// 接触对一端的稳定身份。
    pub first: RigidBodyId,
    /// 接触对另一端的稳定身份。
    pub second: RigidBodyId,
    /// 接触生命周期变更。
    pub state: PhysicsContactState,
    /// 是否为传感器重叠事件。
    pub trigger: bool,
}

impl PhysicsContactEvent {
    /// 创建接触生命周期事件，并按稳定 ID 排序两端，保证无方向事件的规范顺序。
    pub fn new(
        first: RigidBodyId,
        second: RigidBodyId,
        state: PhysicsContactState,
        trigger: bool,
    ) -> Self {
        let (first, second) = if first <= second {
            (first, second)
        } else {
            (second, first)
        };
        Self {
            first,
            second,
            state,
            trigger,
        }
    }
}

/// 刚体描述无效的结构化错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RigidBodyDataError {
    /// 位姿位置包含非有限值。
    InvalidPosition,
    /// 旋转含非有限值、零长度或偏离单位长度。
    InvalidRotation,
    /// 线速度或角速度包含非有限值。
    InvalidVelocity,
    /// 质量不是有限非负数。
    InvalidMass,
    /// 重力倍率不是有限非负数。
    InvalidGravityScale,
    /// 三角网格或高度场只允许静态刚体。
    StaticSurfaceRequiresStaticBody,
    /// 碰撞体合同无效。
    Collider(
        /// 由碰撞体合同返回的原始错误。
        ColliderError,
    ),
}

impl fmt::Display for RigidBodyDataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPosition => formatter.write_str("刚体位置必须是有限米制坐标"),
            Self::InvalidRotation => formatter.write_str("刚体旋转必须是有限非零四元数"),
            Self::InvalidVelocity => formatter.write_str("刚体线速度和角速度必须有限"),
            Self::InvalidMass => formatter.write_str("刚体质量必须是有限非负 kg 值"),
            Self::InvalidGravityScale => formatter.write_str("重力倍率必须是有限非负值"),
            Self::StaticSurfaceRequiresStaticBody => {
                formatter.write_str("静态网格和高度场只能附着于静态刚体")
            }
            Self::Collider(error) => write!(formatter, "碰撞体合同无效：{error}"),
        }
    }
}
