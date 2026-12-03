//! 时变动力载荷与执行器信号求值。

use alloc::format;

use super::super::{MechanismError, MotionLaw, evaluate_motion_law};

/// 求值无量纲或带物理单位的标量时律。
pub(super) fn signal(
    load_id: &str,
    law: &MotionLaw,
    time: f64,
) -> Result<f64, MechanismError> {
    evaluate_motion_law(law, time).map(|state| state.position).map_err(|message| {
        MechanismError::InvalidDefinition(format!("动力载荷 {load_id}: {message}"))
    })
}

/// 求值执行器输出并应用可选的物理饱和限制。
pub(super) fn bounded_effort(
    load_id: &str,
    law: &MotionLaw,
    minimum: Option<f64>,
    maximum: Option<f64>,
    time: f64,
) -> Result<f64, MechanismError> {
    if minimum.is_some_and(|value| !value.is_finite())
        || maximum.is_some_and(|value| !value.is_finite())
        || matches!((minimum, maximum), (Some(lower), Some(upper)) if lower > upper)
    {
        return Err(MechanismError::InvalidDefinition(format!(
            "执行器 {load_id} 的输出限制无效"
        )));
    }
    let value = signal(load_id, law, time)?;
    Ok(value.clamp(minimum.unwrap_or(f64::NEG_INFINITY),
        maximum.unwrap_or(f64::INFINITY)))
}
