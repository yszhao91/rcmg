//! 机构驱动分段边界与冲量的统一事件计划。

use alloc::{string::{String, ToString}, vec::Vec};
use core::fmt;
use rcmg_spatial::{
    EventCalendarError, EventTime, EventTimeWindow, KineticEventCalendar,
};

use super::{DynamicLoad, MechanismSystem, MotionLaw, motion_law_boundaries};

/// 机构事件来源类别，参与稳定事件身份排序。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MechanismEventSourceKind {
    /// 驱动时律分段边界。
    DriverBoundary,
    /// 开环广义执行器时律边界。
    GeneralizedEffortBoundary,
    /// 闭环伺服目标时律边界。
    ServoBoundary,
    /// 空间扳手幅值时律边界。
    WrenchBoundary,
    /// 广义坐标冲量。
    GeneralizedImpulse,
    /// 刚体线冲量。
    BodyImpulse,
    /// 刚体角冲量。
    AngularImpulse,
}

/// 一个时间窗内稳定可重建的机构事件身份。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct MechanismEventId {
    /// 事件来源类别。
    pub source_kind: MechanismEventSourceKind,
    /// 事件来源对象的稳定标识。
    pub source_id: String,
    /// 事件发生时间。
    pub event_time: EventTime,
}

/// 积分器到达事件时必须执行的数值语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MechanismEventEffect {
    /// 位置值发生不连续变化。
    PositionDiscontinuity,
    /// 一阶导数发生不连续变化。
    DerivativeDiscontinuity,
    /// 二阶导数发生不连续变化。
    AccelerationDiscontinuity,
    /// 表格时律采样边界。
    SampleBoundary,
    /// 光滑时律分段边界。
    SmoothSegmentBoundary,
    /// 需要瞬时施加的冲量。
    Impulse,
}

/// 机构事件载荷，不包含求解器或组件对象所有权。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MechanismScheduledEvent {
    /// 积分器到达事件时应采用的处理语义。
    pub effect: MechanismEventEffect,
}

/// 机构事件计划构造错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MechanismEventScheduleError {
    /// 请求的时间窗非法。
    InvalidWindow,
    /// 某个事件来源的时律定义非法。
    InvalidLaw {
        /// 非法时律所属对象的稳定标识。
        source_id: String,
        /// 时律校验诊断。
        message: &'static str,
    },
    /// 底层确定性事件日历错误。
    Calendar(EventCalendarError),
}

impl fmt::Display for MechanismEventScheduleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWindow => formatter.write_str("机构事件计划时间窗无效"),
            Self::InvalidLaw { source_id, message } => {
                write!(formatter, "机构事件来源 {source_id} 的时律无效: {message}")
            }
            Self::Calendar(error) => write!(formatter, "机构事件日历失败: {error}"),
        }
    }
}

impl From<EventCalendarError> for MechanismEventScheduleError {
    fn from(value: EventCalendarError) -> Self { Self::Calendar(value) }
}

/// 指定求解时间窗内、按时间和稳定身份确定性排序的机构事件计划。
#[derive(Debug, Clone)]
pub struct MechanismEventSchedule {
    window: EventTimeWindow,
    calendar: KineticEventCalendar<MechanismEventId, MechanismScheduledEvent>,
}

impl MechanismEventSchedule {
    /// 返回该计划覆盖的闭时间窗。
    pub const fn window(&self) -> EventTimeWindow { self.window }

    /// 查看下一事件但不将其移出计划。
    pub fn peek_next(
        &self,
    ) -> Option<(&MechanismEventId, EventTime, &MechanismScheduledEvent)> {
        self.calendar.peek_next()
    }

    /// 移出并返回下一事件。
    pub fn pop_next(
        &mut self,
    ) -> Option<(MechanismEventId, EventTime, MechanismScheduledEvent)> {
        self.calendar.pop_next()
    }

    /// 移出并返回不晚于指定时间的全部事件。
    pub fn drain_through(
        &mut self,
        time: EventTime,
    ) -> Vec<(MechanismEventId, EventTime, MechanismScheduledEvent)> {
        self.calendar.drain_through(time)
    }

    /// 返回按时间排序且去重的积分分段边界。
    pub fn boundary_times(&self) -> Vec<f64> {
        let mut times = self.calendar.events_in(self.window).into_iter()
            .map(|(_, time, _)| time.value()).collect::<Vec<_>>();
        times.dedup_by(|left, right| *left == *right);
        times
    }

    /// 返回尚未消费的事件数量。
    pub fn len(&self) -> usize { self.calendar.len() }
    /// 返回计划是否已无待处理事件。
    pub fn is_empty(&self) -> bool { self.calendar.is_empty() }
}

#[derive(Debug)]
struct PendingEvent {
    id: MechanismEventId,
    time: EventTime,
    payload: MechanismScheduledEvent,
}

/// 收集驱动分段边界、执行器边界和冲量，构造机构积分事件计划。
pub fn build_mechanism_event_schedule(
    system: &MechanismSystem,
    start: f64,
    end: f64,
) -> Result<MechanismEventSchedule, MechanismEventScheduleError> {
    let window = EventTimeWindow::new(EventTime::new(start)?, EventTime::new(end)?)
        .map_err(|_| MechanismEventScheduleError::InvalidWindow)?;
    let mut pending = Vec::new();
    for driver in system.drivers.iter().filter(|driver| driver.enabled) {
        append_law(&mut pending, MechanismEventSourceKind::DriverBoundary,
            &driver.id, &driver.law, start, end)?;
    }
    for load in &system.loads { append_load(&mut pending, load, start, end)?; }
    pending.sort_by(|left, right| left.time.cmp(&right.time).then_with(|| left.id.cmp(&right.id)));
    let mut calendar = KineticEventCalendar::new();
    for event in pending { calendar.schedule(event.id, event.time, event.payload)?; }
    Ok(MechanismEventSchedule { window, calendar })
}

/// 返回动力积分必须依次命中的事件边界，并始终包含输出区间终点。
pub fn mechanism_integration_boundaries(
    system: &MechanismSystem,
    start: f64,
    end: f64,
) -> Result<Vec<f64>, MechanismEventScheduleError> {
    let mut boundaries = build_mechanism_event_schedule(system, start, end)?.boundary_times();
    if boundaries.last().is_none_or(|boundary| *boundary != end) {
        boundaries.push(end);
    }
    Ok(boundaries)
}

fn append_load(
    output: &mut Vec<PendingEvent>,
    load: &DynamicLoad,
    start: f64,
    end: f64,
) -> Result<(), MechanismEventScheduleError> {
    match load {
        DynamicLoad::GeneralizedEffort { id, law, .. } => append_law(output,
            MechanismEventSourceKind::GeneralizedEffortBoundary, id, law, start, end),
        DynamicLoad::GeneralizedServo { id, target, .. } => append_law(output,
            MechanismEventSourceKind::ServoBoundary, id, target, start, end),
        DynamicLoad::BodyWrench { id, amplitude, .. } => append_law(output,
            MechanismEventSourceKind::WrenchBoundary, id, amplitude, start, end),
        DynamicLoad::GeneralizedImpulse { id, event_time, .. } => append_impulse(output,
            MechanismEventSourceKind::GeneralizedImpulse, id, *event_time, start, end),
        DynamicLoad::Impulse { id, event_time, .. } => append_impulse(output,
            MechanismEventSourceKind::BodyImpulse, id, *event_time, start, end),
        DynamicLoad::AngularImpulse { id, event_time, .. } => append_impulse(output,
            MechanismEventSourceKind::AngularImpulse, id, *event_time, start, end),
        DynamicLoad::GeneralizedForce { .. } | DynamicLoad::SpringDamper { .. }
        | DynamicLoad::BodyForce { .. } | DynamicLoad::BodyTorque { .. }
        | DynamicLoad::Gravity { .. } => Ok(()),
    }
}

fn append_law(
    output: &mut Vec<PendingEvent>,
    source_kind: MechanismEventSourceKind,
    source_id: &str,
    law: &MotionLaw,
    start: f64,
    end: f64,
) -> Result<(), MechanismEventScheduleError> {
    let boundaries = motion_law_boundaries(law, start, end).map_err(|message| {
        MechanismEventScheduleError::InvalidLaw { source_id: source_id.to_string(), message }
    })?;
    let effect = law_effect(law);
    for boundary in boundaries {
        let time = EventTime::new(boundary)?;
        output.push(PendingEvent {
            id: MechanismEventId { source_kind, source_id: source_id.to_string(), event_time: time },
            time,
            payload: MechanismScheduledEvent { effect },
        });
    }
    Ok(())
}

fn append_impulse(
    output: &mut Vec<PendingEvent>,
    source_kind: MechanismEventSourceKind,
    source_id: &str,
    time: f64,
    start: f64,
    end: f64,
) -> Result<(), MechanismEventScheduleError> {
    let time = EventTime::new(time)?;
    if time.value() > start && time.value() <= end {
        output.push(PendingEvent {
            id: MechanismEventId { source_kind, source_id: source_id.to_string(), event_time: time },
            time,
            payload: MechanismScheduledEvent { effect: MechanismEventEffect::Impulse },
        });
    }
    Ok(())
}

const fn law_effect(law: &MotionLaw) -> MechanismEventEffect {
    match law {
        MotionLaw::Step { .. } | MotionLaw::Pulse { .. } => MechanismEventEffect::PositionDiscontinuity,
        MotionLaw::ConstantVelocity { .. } | MotionLaw::ConstantAcceleration { .. } =>
            MechanismEventEffect::DerivativeDiscontinuity,
        MotionLaw::Trapezoidal { .. } => MechanismEventEffect::AccelerationDiscontinuity,
        MotionLaw::Table { .. } => MechanismEventEffect::SampleBoundary,
        MotionLaw::QuinticSCurve { .. } => MechanismEventEffect::SmoothSegmentBoundary,
        MotionLaw::Position { .. } | MotionLaw::Harmonic { .. } =>
            MechanismEventEffect::SmoothSegmentBoundary,
    }
}
