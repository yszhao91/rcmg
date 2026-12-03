//! 装配驱动时律求值。

use alloc::vec::Vec;

use super::{MotionLaw, TableExtrapolation, TableInterpolation, TimeSample};

/// 驱动在某一时刻的位置、速度和加速度。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MotionState {
    /// 当前位移或转角。
    pub position: f64,
    /// 当前线速度或角速度。
    pub velocity: f64,
    /// 当前线加速度或角加速度。
    pub acceleration: f64,
}

/// 计算驱动时律，返回 SI 单位状态。
pub fn evaluate_motion_law(law: &MotionLaw, time: f64) -> Result<MotionState, &'static str> {
    if !time.is_finite() { return Err("驱动采样时间必须为有限数"); }
    match law {
        MotionLaw::Position { value } => finite(MotionState { position: *value, ..Default::default() }),
        MotionLaw::ConstantVelocity { initial, velocity, start_time } => {
            let t = (time - start_time).max(0.0);
            finite(MotionState { position: initial + velocity * t, velocity: if time >= *start_time { *velocity } else { 0.0 }, acceleration: 0.0 })
        }
        MotionLaw::ConstantAcceleration { initial, initial_velocity, acceleration, start_time } => {
            let t = (time - start_time).max(0.0);
            finite(MotionState { position: initial + initial_velocity * t + 0.5 * acceleration * t * t,
                velocity: if time >= *start_time { initial_velocity + acceleration * t } else { 0.0 },
                acceleration: if time >= *start_time { *acceleration } else { 0.0 } })
        }
        MotionLaw::Trapezoidal { start, distance, start_time, acceleration_time, cruise_time, deceleration_time } => {
            trapezoidal(*start, *distance, time - start_time, *acceleration_time, *cruise_time, *deceleration_time)
        }
        MotionLaw::QuinticSCurve { start, distance, start_time, duration } => {
            if !duration.is_finite() || *duration <= 0.0 { return Err("S 曲线时长必须为正有限数"); }
            let u = ((time - start_time) / duration).clamp(0.0, 1.0);
            let p = 10.0*u.powi(3) - 15.0*u.powi(4) + 6.0*u.powi(5);
            let dp = (30.0*u.powi(2) - 60.0*u.powi(3) + 30.0*u.powi(4)) / duration;
            let ddp = (60.0*u - 180.0*u.powi(2) + 120.0*u.powi(3)) / duration.powi(2);
            finite(MotionState { position: start + distance*p, velocity: distance*dp, acceleration: distance*ddp })
        }
        MotionLaw::Harmonic { offset, amplitude, angular_frequency, phase } => {
            let a = angular_frequency * time + phase;
            finite(MotionState { position: offset + amplitude*a.sin(), velocity: amplitude*angular_frequency*a.cos(),
                acceleration: -amplitude*angular_frequency.powi(2)*a.sin() })
        }
        MotionLaw::Table { samples, extrapolation, interpolation } =>
            table(samples, *extrapolation, *interpolation, time),
        MotionLaw::Step { before, after, event_time } => finite(MotionState { position: if time < *event_time { *before } else { *after }, ..Default::default() }),
        MotionLaw::Pulse { base, amplitude, start_time, duration } => {
            if !duration.is_finite() || *duration < 0.0 { return Err("脉冲时长不能为负数"); }
            let active = time >= *start_time && time < *start_time + *duration;
            finite(MotionState { position: base + if active { *amplitude } else { 0.0 }, ..Default::default() })
        }
    }
}

/// 返回一个时律在开区间 `(start, end]` 内必须精确命中的分段边界。
///
/// 自适应积分器应在这些时间点结束当前积分段，避免跨越不连续值或导数。
pub fn motion_law_boundaries(
    law: &MotionLaw,
    start: f64,
    end: f64,
) -> Result<Vec<f64>, &'static str> {
    if !start.is_finite() || !end.is_finite() || end < start {
        return Err("时律边界查询区间无效");
    }
    let mut result = Vec::new();
    match law {
        MotionLaw::Position { .. } | MotionLaw::Harmonic { .. } => {}
        MotionLaw::ConstantVelocity { start_time, .. }
        | MotionLaw::ConstantAcceleration { start_time, .. } => {
            push_boundary(&mut result, *start_time, start, end)?;
        }
        MotionLaw::Trapezoidal {
            start_time, acceleration_time, cruise_time, deceleration_time, ..
        } => {
            if [*acceleration_time, *cruise_time, *deceleration_time]
                .into_iter().any(|value| !value.is_finite() || value < 0.0)
                || *acceleration_time <= 0.0 || *deceleration_time <= 0.0
            {
                return Err("梯形速度的阶段时长无效");
            }
            for boundary in [
                *start_time,
                *start_time + *acceleration_time,
                *start_time + *acceleration_time + *cruise_time,
                *start_time + *acceleration_time + *cruise_time + *deceleration_time,
            ] { push_boundary(&mut result, boundary, start, end)?; }
        }
        MotionLaw::QuinticSCurve { start_time, duration, .. } => {
            if !duration.is_finite() || *duration <= 0.0 {
                return Err("S 曲线时长必须为正有限数");
            }
            push_boundary(&mut result, *start_time, start, end)?;
            push_boundary(&mut result, *start_time + *duration, start, end)?;
        }
        MotionLaw::Table { samples, extrapolation, .. } => {
            table_boundaries(samples, *extrapolation, start, end, &mut result)?;
        }
        MotionLaw::Step { event_time, .. } => {
            push_boundary(&mut result, *event_time, start, end)?;
        }
        MotionLaw::Pulse { start_time, duration, .. } => {
            if !duration.is_finite() || *duration < 0.0 {
                return Err("脉冲时长不能为负数");
            }
            push_boundary(&mut result, *start_time, start, end)?;
            push_boundary(&mut result, *start_time + *duration, start, end)?;
        }
    }
    result.sort_by(f64::total_cmp);
    result.dedup_by(|left, right| nearly_equal(*left, *right));
    Ok(result)
}

fn table_boundaries(
    samples: &[TimeSample],
    extrapolation: TableExtrapolation,
    start: f64,
    end: f64,
    result: &mut Vec<f64>,
) -> Result<(), &'static str> {
    validate_samples(samples)?;
    if !matches!(extrapolation, TableExtrapolation::Repeat) || samples.len() == 1 {
        for sample in samples { push_boundary(result, sample.time, start, end)?; }
        return Ok(());
    }
    let period = samples[samples.len() - 1].time - samples[0].time;
    let mut count = 0usize;
    for sample in &samples[..samples.len() - 1] {
        let cycles = ((start - sample.time) / period).floor();
        let mut boundary = sample.time + cycles * period;
        while boundary <= start {
            let next = boundary + period;
            if next <= boundary { return Err("重复表格时律的周期无法推进浮点时间"); }
            boundary = next;
        }
        while boundary <= end {
            push_boundary(result, boundary, start, end)?;
            count += 1;
            if count > 100_000 { return Err("单次查询的重复表格时律边界超过 100000 个"); }
            let next = boundary + period;
            if next <= boundary { return Err("重复表格时律的周期无法推进浮点时间"); }
            boundary = next;
        }
    }
    Ok(())
}

fn push_boundary(
    result: &mut Vec<f64>,
    boundary: f64,
    start: f64,
    end: f64,
) -> Result<(), &'static str> {
    if !boundary.is_finite() { return Err("时律边界包含非有限时间"); }
    if boundary > start && boundary <= end { result.push(boundary); }
    Ok(())
}

fn validate_samples(samples: &[TimeSample]) -> Result<(), &'static str> {
    if samples.is_empty() { return Err("表格驱动至少需要一个采样点"); }
    if samples.iter().any(|value| ![value.time,value.value,value.in_tangent,value.out_tangent]
        .into_iter().all(f64::is_finite))
        || samples.windows(2).any(|pair| pair[0].time >= pair[1].time)
    {
        return Err("表格驱动时间必须严格递增且全部为有限数");
    }
    Ok(())
}

fn nearly_equal(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1.0e-12 * left.abs().max(right.abs()).max(1.0)
}

fn trapezoidal(start: f64, distance: f64, t: f64, ta: f64, tc: f64, td: f64) -> Result<MotionState, &'static str> {
    if [ta, tc, td].into_iter().any(|v| !v.is_finite() || v < 0.0) || ta <= 0.0 || td <= 0.0 {
        return Err("梯形速度的加速和减速时长必须为正，匀速时长不能为负");
    }
    let vmax = distance / (tc + 0.5 * (ta + td));
    let aa = vmax / ta; let ad = vmax / td; let total = ta + tc + td;
    let state = if t <= 0.0 { MotionState { position: start, ..Default::default() } }
    else if t < ta { MotionState { position: start + 0.5*aa*t*t, velocity: aa*t, acceleration: aa } }
    else if t < ta + tc { let u=t-ta; MotionState { position:start+0.5*vmax*ta+vmax*u,velocity:vmax,acceleration:0.0 } }
    else if t < total { let u=t-ta-tc; MotionState { position:start+0.5*vmax*ta+vmax*tc+vmax*u-0.5*ad*u*u,velocity:vmax-ad*u,acceleration:-ad } }
    else { MotionState { position: start + distance, ..Default::default() } };
    finite(state)
}

fn table(samples: &[TimeSample], extrapolation: TableExtrapolation,
    interpolation: TableInterpolation, time: f64) -> Result<MotionState, &'static str> {
    validate_samples(samples)?;
    if samples.len() == 1 { return Ok(MotionState { position: samples[0].value, ..Default::default() }); }
    let first=samples[0]; let last=samples[samples.len()-1];
    let t=match extrapolation { TableExtrapolation::Repeat if time < first.time || time > last.time => {
        first.time + (time-first.time).rem_euclid(last.time-first.time)
    }, _ => time };
    let pair=if t <= first.time { (&samples[0],&samples[1]) } else if t >= last.time { (&samples[samples.len()-2],&samples[samples.len()-1]) }
        else { let at=samples.windows(2).position(|v|t>=v[0].time&&t<=v[1].time).unwrap_or(0);(&samples[at],&samples[at+1]) };
    if matches!(extrapolation,TableExtrapolation::Hold) && t <= first.time { return Ok(MotionState{position:first.value,..Default::default()}); }
    if matches!(extrapolation,TableExtrapolation::Hold) && t >= last.time { return Ok(MotionState{position:last.value,..Default::default()}); }
    let span=pair.1.time-pair.0.time;let unit=(t-pair.0.time)/span;
    let state=match interpolation{
        TableInterpolation::Step=>MotionState{position:pair.0.value,..Default::default()},
        TableInterpolation::Linear=>{let velocity=(pair.1.value-pair.0.value)/span;
            MotionState{position:pair.0.value+velocity*(t-pair.0.time),velocity,acceleration:0.0}}
        TableInterpolation::CubicHermite=>{
            let u2=unit*unit;let u3=u2*unit;
            let h00=2.0*u3-3.0*u2+1.0;let h10=u3-2.0*u2+unit;
            let h01=-2.0*u3+3.0*u2;let h11=u3-u2;
            let dh00=6.0*u2-6.0*unit;let dh10=3.0*u2-4.0*unit+1.0;
            let dh01=-dh00;let dh11=3.0*u2-2.0*unit;
            let d2h00=12.0*unit-6.0;let d2h10=6.0*unit-4.0;
            let d2h01=-d2h00;let d2h11=6.0*unit-2.0;
            MotionState{
                position:h00*pair.0.value+h10*span*pair.0.out_tangent+h01*pair.1.value+h11*span*pair.1.in_tangent,
                velocity:(dh00*pair.0.value+dh01*pair.1.value)/span+dh10*pair.0.out_tangent+dh11*pair.1.in_tangent,
                acceleration:(d2h00*pair.0.value+d2h01*pair.1.value)/(span*span)
                    +(d2h10*pair.0.out_tangent+d2h11*pair.1.in_tangent)/span,
            }
        }
    };
    finite(state)
}

fn finite(value: MotionState) -> Result<MotionState, &'static str> {
    if [value.position,value.velocity,value.acceleration].into_iter().all(f64::is_finite) { Ok(value) } else { Err("驱动求值产生非有限数") }
}
