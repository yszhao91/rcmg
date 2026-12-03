//! 动力学证书与机构事件的确定性事件日历。
//!
//! 结构只管理稳定 ID、时间和泛型载荷，不解释碰撞、约束或控制器语义。

use alloc::{collections::BTreeMap, vec::Vec};
use core::{cmp::Ordering, fmt};

/// 经过有限值校验、可全序比较的事件时间。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventTime(f64);

impl EventTime {
    pub fn new(value: f64) -> Result<Self, EventCalendarError> {
        let value = if value == 0.0 { 0.0 } else { value };
        value
            .is_finite()
            .then_some(Self(value))
            .ok_or(EventCalendarError::InvalidTime)
    }

    pub const fn value(self) -> f64 {
        self.0
    }
}

impl Eq for EventTime {}
impl PartialOrd for EventTime {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for EventTime {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// 闭事件时间窗。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventTimeWindow {
    start: EventTime,
    end: EventTime,
}

impl EventTimeWindow {
    pub fn new(start: EventTime, end: EventTime) -> Result<Self, EventCalendarError> {
        (start <= end)
            .then_some(Self { start, end })
            .ok_or(EventCalendarError::InvalidTimeWindow)
    }

    pub const fn start(self) -> EventTime {
        self.start
    }
    pub const fn end(self) -> EventTime {
        self.end
    }
}

/// 事件日历操作错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventCalendarError {
    InvalidTime,
    InvalidTimeWindow,
    DuplicateId,
    MissingId,
    SequenceExhausted,
}

impl fmt::Display for EventCalendarError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTime => "事件时间必须是有限数",
            Self::InvalidTimeWindow => "事件时间窗不能反向",
            Self::DuplicateId => "事件稳定 ID 重复",
            Self::MissingId => "事件稳定 ID 不存在",
            Self::SequenceExhausted => "事件确定性序号已耗尽",
        })
    }
}

#[derive(Debug, Clone)]
struct EventRecord<P> {
    time: EventTime,
    sequence: u64,
    payload: P,
}

/// 支持稳定取消、重排、同刻确定性顺序和区间查询的事件日历。
#[derive(Debug, Clone)]
pub struct KineticEventCalendar<I, P> {
    order: BTreeMap<(EventTime, u64), I>,
    events: BTreeMap<I, EventRecord<P>>,
    next_sequence: u64,
}

impl<I: Ord + Clone, P> KineticEventCalendar<I, P> {
    pub fn new() -> Self {
        Self {
            order: BTreeMap::new(),
            events: BTreeMap::new(),
            next_sequence: 0,
        }
    }

    pub fn schedule(
        &mut self,
        id: I,
        time: EventTime,
        payload: P,
    ) -> Result<(), EventCalendarError> {
        if self.events.contains_key(&id) {
            return Err(EventCalendarError::DuplicateId);
        }
        let sequence = self.take_sequence()?;
        self.order.insert((time, sequence), id.clone());
        self.events.insert(
            id,
            EventRecord {
                time,
                sequence,
                payload,
            },
        );
        Ok(())
    }

    pub fn reschedule(&mut self, id: &I, time: EventTime) -> Result<(), EventCalendarError> {
        if !self.events.contains_key(id) {
            return Err(EventCalendarError::MissingId);
        }
        let sequence = self.take_sequence()?;
        let event = self
            .events
            .get_mut(id)
            .expect("已验证的事件稳定 ID 必须存在");
        self.order.remove(&(event.time, event.sequence));
        event.time = time;
        event.sequence = sequence;
        self.order.insert((time, sequence), id.clone());
        Ok(())
    }

    pub fn cancel(&mut self, id: &I) -> Option<P> {
        let event = self.events.remove(id)?;
        self.order.remove(&(event.time, event.sequence));
        Some(event.payload)
    }

    pub fn peek_next(&self) -> Option<(&I, EventTime, &P)> {
        let (_, id) = self.order.first_key_value()?;
        let event = &self.events[id];
        Some((id, event.time, &event.payload))
    }

    pub fn pop_next(&mut self) -> Option<(I, EventTime, P)> {
        let (key, id) = self.order.pop_first()?;
        let event = self
            .events
            .remove(&id)
            .expect("事件顺序索引与载荷索引必须一致");
        debug_assert_eq!(key, (event.time, event.sequence));
        Some((id, event.time, event.payload))
    }

    pub fn drain_through(&mut self, time: EventTime) -> Vec<(I, EventTime, P)> {
        let mut output = Vec::new();
        while self
            .peek_next()
            .is_some_and(|(_, event_time, _)| event_time <= time)
        {
            if let Some(event) = self.pop_next() {
                output.push(event);
            }
        }
        output
    }

    pub fn events_in(&self, window: EventTimeWindow) -> Vec<(&I, EventTime, &P)> {
        self.order
            .range((window.start(), 0)..=(window.end(), u64::MAX))
            .filter_map(|(_, id)| {
                self.events
                    .get_key_value(id)
                    .map(|(id, event)| (id, event.time, &event.payload))
            })
            .collect()
    }

    pub fn contains(&self, id: &I) -> bool {
        self.events.contains_key(id)
    }
    pub fn len(&self) -> usize {
        self.events.len()
    }
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    fn take_sequence(&mut self) -> Result<u64, EventCalendarError> {
        let value = self.next_sequence;
        self.next_sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(EventCalendarError::SequenceExhausted)?;
        Ok(value)
    }
}

impl<I: Ord + Clone, P> Default for KineticEventCalendar<I, P> {
    fn default() -> Self {
        Self::new()
    }
}
