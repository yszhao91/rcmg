//! ODE 公共数据模型。

use alloc::{string::String, vec::Vec};
use core::fmt;

/// 事件允许的零点穿越方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventDirection {
    /// 任意方向。
    Any,
    /// 从负值穿越到正值。
    Rising,
    /// 从正值穿越到负值。
    Falling,
}

/// ODE 积分事件接口。
pub trait OdeEvent {
    /// 稳定事件名称。
    fn name(&self) -> &str;
    /// 计算事件标量；零点表示事件发生。
    fn value(&self, time: f64, state: &[f64]) -> f64;
    /// 返回允许的穿越方向。
    fn direction(&self) -> EventDirection {
        EventDirection::Any
    }
    /// 事件发生后是否终止积分。
    fn terminal(&self) -> bool {
        false
    }
}

/// Dormand-Prince RK45 配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OdeOptions {
    /// 每个状态分量的绝对误差预算。
    pub absolute_tolerance: f64,
    /// 相对于状态尺度的误差预算。
    pub relative_tolerance: f64,
    /// 初始步长绝对值。
    pub initial_step: f64,
    /// 最小步长绝对值。
    pub minimum_step: f64,
    /// 最大步长绝对值。
    pub maximum_step: f64,
    /// 最大尝试步数，包含拒绝步。
    pub maximum_steps: usize,
    /// 已接受步的Hermite插值上，事件时间包围的最大宽度。
    /// 这不是原微分方程真实轨迹的事件时间认证界。
    pub event_time_tolerance: f64,
    /// 每个事件最多二分次数，不包含端点和最终达标候选的有限性求值。
    pub maximum_event_iterations: u16,
}

impl Default for OdeOptions {
    fn default() -> Self {
        Self {
            absolute_tolerance: 1.0e-9,
            relative_tolerance: 1.0e-7,
            initial_step: 1.0e-3,
            minimum_step: 1.0e-12,
            maximum_step: 0.1,
            maximum_steps: 100_000,
            event_time_tolerance: 1.0e-10,
            maximum_event_iterations: 64,
        }
    }
}

/// 一个被接受的积分采样。
#[derive(Debug, Clone, PartialEq)]
pub struct OdeSample {
    /// 采样时间。
    pub time: f64,
    /// 状态向量。
    pub state: Vec<f64>,
}

/// 一次事件发生记录。
#[derive(Debug, Clone, PartialEq)]
pub struct OdeEventOccurrence {
    /// 输入事件数组索引。
    pub event_index: usize,
    /// 事件名称快照。
    pub name: String,
    /// 定位后的事件时间。
    pub time: f64,
    /// 事件处 Hermite 插值状态。
    pub state: Vec<f64>,
    /// 事件是否终止积分。
    pub terminal: bool,
}

/// ODE 积分终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OdeTermination {
    /// 到达请求终止时间。
    EndTime,
    /// 遇到终止事件。
    TerminalEvent,
}

/// ODE 完整积分结果。
#[derive(Debug, Clone, PartialEq)]
pub struct OdeSolution {
    /// 初始采样及所有被接受步。
    pub samples: Vec<OdeSample>,
    /// 按积分方向排列的事件记录。
    pub events: Vec<OdeEventOccurrence>,
    /// 被接受步数量。
    pub accepted_steps: usize,
    /// 被拒绝步数量。
    pub rejected_steps: usize,
    /// 终止原因。
    pub termination: OdeTermination,
}

/// ODE 求解错误。
#[derive(Debug, Clone, PartialEq)]
pub enum OdeSolveError<E> {
    /// 微分方程闭包返回的领域错误。
    Evaluation(E),
    /// 时间、状态或配置非法。
    InvalidInput,
    /// 导数输出维数发生变化。
    DerivativeDimensionChanged,
    /// 导数或状态产生 NaN/无穷值。
    NonFiniteValue,
    /// 误差预算要求的步长小于最小步长，或事件区间无法表示时间推进。
    StepUnderflow,
    /// 达到最大尝试步数。
    MaximumSteps,
    /// 事件时间包围未达容差，已耗尽二分预算或无法继续细分。
    EventIterationLimit,
}

impl<E: fmt::Display> fmt::Display for OdeSolveError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluation(error) => write!(formatter, "ODE 求值失败: {error}"),
            Self::InvalidInput => formatter.write_str("ODE 输入或配置非法"),
            Self::DerivativeDimensionChanged => formatter.write_str("ODE 导数维数发生变化"),
            Self::NonFiniteValue => formatter.write_str("ODE 求值产生非有限数"),
            Self::StepUnderflow => formatter.write_str("ODE 步长低于最小值或无法表示时间推进"),
            Self::MaximumSteps => formatter.write_str("ODE 达到最大尝试步数"),
            Self::EventIterationLimit => {
                formatter.write_str("ODE 事件定位未达容差：预算耗尽或无法继续细分")
            }
        }
    }
}
