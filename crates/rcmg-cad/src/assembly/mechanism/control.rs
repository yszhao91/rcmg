//! 机构广义坐标的闭环控制数学。

use alloc::{format, string::ToString};

use super::{MechanismError, MotionLaw, MotionState, evaluate_motion_law};

/// PD 反馈和目标加速度前馈增益。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ServoGains {
    /// 位置误差比例增益。
    pub proportional: f64,
    /// 速度误差微分增益。
    pub derivative: f64,
    /// 目标加速度前馈增益。
    pub acceleration_feedforward: f64,
}

/// 广义力或转矩输出限制。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EffortLimits {
    /// 可选最小广义力或转矩。
    pub minimum: Option<f64>,
    /// 可选最大广义力或转矩。
    pub maximum: Option<f64>,
}

/// 一个时刻的闭环伺服计算结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ServoEvaluation {
    /// 目标时律在当前时刻的状态。
    pub target: MotionState,
    /// 目标位置减实际位置。
    pub position_error: f64,
    /// 目标速度减实际速度。
    pub velocity_error: f64,
    /// 反馈项产生的力或转矩。
    pub feedback_effort: f64,
    /// 前馈项产生的力或转矩。
    pub feedforward_effort: f64,
    /// 应用限幅前的请求输出。
    pub requested_effort: f64,
    /// 应用限幅后的实际输出。
    pub applied_effort: f64,
    /// 实际输出是否被限幅。
    pub saturated: bool,
}

/// 求值通用广义坐标伺服器。
pub fn evaluate_generalized_servo(
    target_law: &MotionLaw,
    time: f64,
    position: f64,
    velocity: f64,
    gains: ServoGains,
    limits: EffortLimits,
) -> Result<ServoEvaluation, MechanismError> {
    validate(position, velocity, gains, limits)?;
    let target = evaluate_motion_law(target_law, time)
        .map_err(|message| MechanismError::InvalidDefinition(format!(
            "伺服目标时律无效: {message}"
        )))?;
    let position_error = target.position - position;
    let velocity_error = target.velocity - velocity;
    let feedback_effort = gains.proportional * position_error
        + gains.derivative * velocity_error;
    let feedforward_effort = gains.acceleration_feedforward * target.acceleration;
    let requested_effort = feedback_effort + feedforward_effort;
    if !requested_effort.is_finite() {
        return Err(MechanismError::InvalidDefinition(
            "伺服输出产生非有限数".to_string(),
        ));
    }
    let applied_effort = requested_effort.clamp(
        limits.minimum.unwrap_or(f64::NEG_INFINITY),
        limits.maximum.unwrap_or(f64::INFINITY),
    );
    Ok(ServoEvaluation {
        target,
        position_error,
        velocity_error,
        feedback_effort,
        feedforward_effort,
        requested_effort,
        applied_effort,
        saturated: applied_effort != requested_effort,
    })
}

fn validate(
    position: f64,
    velocity: f64,
    gains: ServoGains,
    limits: EffortLimits,
) -> Result<(), MechanismError> {
    let valid_gains = gains.proportional.is_finite() && gains.proportional >= 0.0
        && gains.derivative.is_finite() && gains.derivative >= 0.0
        && gains.acceleration_feedforward.is_finite();
    let valid_limits = limits.minimum.is_none_or(f64::is_finite)
        && limits.maximum.is_none_or(f64::is_finite)
        && !matches!((limits.minimum, limits.maximum),
            (Some(lower), Some(upper)) if lower > upper);
    if !position.is_finite() || !velocity.is_finite() || !valid_gains || !valid_limits {
        return Err(MechanismError::InvalidDefinition(
            "伺服状态、增益或输出限制无效".to_string(),
        ));
    }
    Ok(())
}
