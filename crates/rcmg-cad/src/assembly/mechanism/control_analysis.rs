//! 闭环执行器的功率、做功与饱和遥测分析。

use alloc::{string::ToString, vec::Vec};

use super::{
    EffortLimits, MechanismError, MotionLaw, ServoEvaluation, ServoGains,
    evaluate_generalized_servo,
};

/// 动力仿真提供给控制分析的最小状态样本。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ServoStateSample {
    /// 样本时间，单位秒。
    pub time: f64,
    /// 广义坐标位置。
    pub position: f64,
    /// 广义坐标速度。
    pub velocity: f64,
}

/// 一个输出时刻的伺服控制和能量遥测。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ServoTelemetrySample {
    /// 样本时间，单位秒。
    pub time: f64,
    /// 该时刻的伺服求值结果。
    pub evaluation: ServoEvaluation,
    /// 该时刻的机械功率。
    pub mechanical_power: f64,
    /// 截至该时刻累计输入的正功。
    pub cumulative_positive_work: f64,
    /// 截至该时刻累计输出的负功。
    pub cumulative_negative_work: f64,
    /// 截至该时刻累计净功。
    pub cumulative_net_work: f64,
}

/// 一段动力研究中的伺服执行器汇总。
#[derive(Debug, Clone, PartialEq)]
pub struct ServoTelemetryReport {
    /// 按时间排序的遥测样本。
    pub samples: Vec<ServoTelemetrySample>,
    /// 总输入正功。
    pub positive_work: f64,
    /// 总输出负功。
    pub negative_work: f64,
    /// 可再生回收功的正值表示。
    pub regenerative_work: f64,
    /// 总净功。
    pub net_work: f64,
    /// 峰值绝对输出力或转矩。
    pub peak_absolute_effort: f64,
    /// 峰值绝对机械功率。
    pub peak_absolute_power: f64,
    /// 发生输出饱和的样本数量。
    pub saturated_sample_count: usize,
    /// 按时间积分的饱和持续时间。
    pub saturation_duration: f64,
    /// 饱和持续时间占总时长的比例。
    pub saturation_ratio: f64,
}

/// 从动力状态序列计算伺服器逐帧控制量和机械能量。
pub fn analyze_generalized_servo(
    target_law: &MotionLaw,
    gains: ServoGains,
    limits: EffortLimits,
    states: &[ServoStateSample],
) -> Result<ServoTelemetryReport, MechanismError> {
    validate_states(states)?;
    let mut samples = Vec::with_capacity(states.len());
    let mut positive_work = 0.0;
    let mut negative_work = 0.0;
    let mut peak_absolute_effort: f64 = 0.0;
    let mut peak_absolute_power: f64 = 0.0;
    let mut saturated_sample_count = 0usize;
    let mut saturation_duration = 0.0;
    let mut previous_power = 0.0;
    let mut previous_saturated = false;
    for (index, state) in states.iter().enumerate() {
        let evaluation = evaluate_generalized_servo(
            target_law, state.time, state.position, state.velocity, gains, limits,
        )?;
        let mechanical_power = evaluation.applied_effort * state.velocity;
        if index > 0 {
            let duration = state.time - states[index - 1].time;
            let (positive, negative) = split_work(previous_power, mechanical_power, duration);
            positive_work += positive;
            negative_work += negative;
            saturation_duration += 0.5 * duration
                * (u8::from(previous_saturated) + u8::from(evaluation.saturated)) as f64;
        }
        peak_absolute_effort = peak_absolute_effort.max(evaluation.applied_effort.abs());
        peak_absolute_power = peak_absolute_power.max(mechanical_power.abs());
        saturated_sample_count += evaluation.saturated as usize;
        samples.push(ServoTelemetrySample {
            time: state.time,
            evaluation,
            mechanical_power,
            cumulative_positive_work: positive_work,
            cumulative_negative_work: negative_work,
            cumulative_net_work: positive_work + negative_work,
        });
        previous_power = mechanical_power;
        previous_saturated = evaluation.saturated;
    }
    let duration = states.last().unwrap().time - states[0].time;
    let saturation_ratio = if duration > 0.0 {
        saturation_duration / duration
    } else {
        f64::from(previous_saturated)
    };
    Ok(ServoTelemetryReport {
        samples,
        positive_work,
        negative_work,
        regenerative_work: -negative_work,
        net_work: positive_work + negative_work,
        peak_absolute_effort,
        peak_absolute_power,
        saturated_sample_count,
        saturation_duration,
        saturation_ratio,
    })
}

fn validate_states(states: &[ServoStateSample]) -> Result<(), MechanismError> {
    if states.is_empty() {
        return Err(MechanismError::InvalidDefinition(
            "伺服遥测至少需要一个状态样本".to_string(),
        ));
    }
    if states.iter().any(|sample| {
        !sample.time.is_finite() || !sample.position.is_finite() || !sample.velocity.is_finite()
    }) || states.windows(2).any(|pair| pair[0].time >= pair[1].time) {
        return Err(MechanismError::InvalidDefinition(
            "伺服遥测时间必须严格递增且状态必须为有限数".to_string(),
        ));
    }
    Ok(())
}

fn split_work(first: f64, second: f64, duration: f64) -> (f64, f64) {
    if first >= 0.0 && second >= 0.0 {
        return (0.5 * (first + second) * duration, 0.0);
    }
    if first <= 0.0 && second <= 0.0 {
        return (0.0, 0.5 * (first + second) * duration);
    }
    let first_duration = duration * first.abs() / (first.abs() + second.abs());
    let first_work = 0.5 * first * first_duration;
    let second_work = 0.5 * second * (duration - first_duration);
    if first > 0.0 { (first_work, second_work) } else { (second_work, first_work) }
}
