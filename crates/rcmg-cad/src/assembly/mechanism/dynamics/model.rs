use alloc::{string::String, vec::Vec};

use super::super::MechanismEvaluation;

/// 广义质量矩阵的来源策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicMassModel {
    /// 使用每个广义坐标声明的标量等效质量或转动惯量。
    GeneralizedDiagonal,
    /// 仅使用组件刚体质量属性和运动 Jacobian 装配质量矩阵。
    RigidComponents,
    /// 将组件刚体质量矩阵与广义坐标附加质量相加。
    Hybrid,
}

/// 动力仿真的一个确定性输出帧。
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicFrame {
    /// 输出时间。
    pub time: f64,
    /// 广义坐标动能。
    pub kinetic_energy: f64,
    /// 约束投影后的机构求值结果。
    pub evaluation: MechanismEvaluation,
    /// 当前输出区间的接触反力、冲量和互补诊断。
    pub contact: DynamicContactDiagnostics,
}

/// 一个活动接触方向的法向反力。
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicContactReaction {
    /// 接触稳定标识，双侧约束带方向后缀。
    pub contact_id: String,
    /// 法向乘子，单位为对应广义力单位。
    pub normal_force: f64,
}

/// 一个速度级碰撞冲量。
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicContactImpulse {
    /// 接触稳定标识。
    pub contact_id: String,
    /// RK45 定位或外部边界对应的真实事件时间。
    pub time: f64,
    /// 法向冲量，单位为对应广义冲量单位。
    pub normal_impulse: f64,
    /// 有符号摩擦冲量；法向接触记录为零。
    pub friction_impulse: f64,
}

/// 一个输出区间的接触求解诊断。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DynamicContactDiagnostics {
    /// 最近一次内部求值的活动接触反力。
    pub reactions: Vec<DynamicContactReaction>,
    /// 区间内发生的碰撞冲量。
    pub impulses: Vec<DynamicContactImpulse>,
    /// 接触 PGS 最大迭代次数。
    pub maximum_iterations: usize,
    /// 区间内最大互补违约量。
    pub maximum_complementarity_violation: f64,
}

/// 一段动力研究的结果。
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicSimulation {
    /// 按时间排序的输出帧。
    pub frames: Vec<DynamicFrame>,
    /// 未被当前动力映射能力消费的显式诊断。
    pub diagnostics: Vec<String>,
    /// RK45 接受的内部积分步总数。
    pub accepted_internal_steps: usize,
    /// RK45 拒绝的内部积分步总数。
    pub rejected_internal_steps: usize,
    /// 按稳定接触 ID 聚合的反力与冲量时间序列。
    pub contact_history: Vec<DynamicContactHistory>,
}

/// 一个接触在某个输出时间的动力样本。
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicContactHistorySample {
    /// 输出时间。
    pub time: f64,
    /// 当前法向反力；没有连续反力时为零。
    pub normal_force: f64,
    /// 当前区间法向冲量；没有冲击时为零。
    pub normal_impulse: f64,
    /// 当前区间有符号摩擦冲量。
    pub friction_impulse: f64,
}

/// 按稳定接触 ID 聚合的完整动力历史。
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicContactHistory {
    /// 接触稳定标识。
    pub contact_id: String,
    /// 按时间递增排列的样本。
    pub samples: Vec<DynamicContactHistorySample>,
}

/// 广义坐标连续动力积分配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicIntegrationOptions {
    /// 每个状态分量的绝对误差预算。
    pub absolute_tolerance: f64,
    /// 相对于状态尺度的误差预算。
    pub relative_tolerance: f64,
    /// 内部积分最小步长。
    pub minimum_internal_step: f64,
    /// 内部积分最大步长。
    pub maximum_internal_step: f64,
    /// 每个输出区间允许的最大尝试步数。
    pub maximum_internal_steps: usize,
    /// 广义质量矩阵来源。
    pub mass_model: DynamicMassModel,
    /// 仅用于线性求解的质量矩阵对角正则量。
    pub mass_matrix_regularization: f64,
    /// Baumgarte 约束稳定化固有频率。
    pub constraint_stabilization_frequency: f64,
    /// Baumgarte 约束稳定化阻尼比。
    pub constraint_stabilization_damping_ratio: f64,
    /// KKT 乘子块的数值正则量。
    pub constraint_regularization: f64,
    /// 约束轨迹方向导数的中心差分步长。
    pub constraint_derivative_step: f64,
    /// 单边接触进入候选活动集的距离。
    pub contact_activation_distance: f64,
    /// 接触穿透稳定化固有频率。
    pub contact_stabilization_frequency: f64,
    /// 接触穿透稳定化阻尼比。
    pub contact_stabilization_damping_ratio: f64,
    /// 接触 PGS 最大迭代次数。
    pub contact_solver_iterations: usize,
    /// 接触互补残差容差。
    pub contact_solver_tolerance: f64,
    /// 接触 PGS 松弛因子。
    pub contact_solver_relaxation: f64,
    /// 每个外部时间区间允许处理的最大接触事件数。
    pub maximum_contact_events_per_interval: usize,
    /// RK45 接触零点定位时间容差。
    pub contact_event_time_tolerance: f64,
}

impl Default for DynamicIntegrationOptions {
    fn default() -> Self {
        Self {
            absolute_tolerance: 1.0e-9,
            relative_tolerance: 1.0e-7,
            minimum_internal_step: 1.0e-12,
            maximum_internal_step: 1.0e-2,
            maximum_internal_steps: 100_000,
            mass_model: DynamicMassModel::GeneralizedDiagonal,
            mass_matrix_regularization: 1.0e-12,
            constraint_stabilization_frequency: 20.0,
            constraint_stabilization_damping_ratio: 1.0,
            constraint_regularization: 1.0e-12,
            constraint_derivative_step: 1.0e-6,
            contact_activation_distance: 1.0e-8,
            contact_stabilization_frequency: 40.0,
            contact_stabilization_damping_ratio: 1.0,
            contact_solver_iterations: 128,
            contact_solver_tolerance: 1.0e-9,
            contact_solver_relaxation: 1.0,
            maximum_contact_events_per_interval: 256,
            contact_event_time_tolerance: 1.0e-10,
        }
    }
}
