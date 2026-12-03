//! 时间有效窗的类型化 Interval Tree 适配。
//!
//! 底层 centered interval tree 与参数域索引共享算法，但时间单位和查询合同独立。

use alloc::vec::Vec;
use core::fmt;
use rcmg_scalar::Interval64;

use crate::{IntervalTree, IntervalTreeError, TimeInterval};

/// 时间区间索引构建或查询错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemporalIntervalError {
    InvalidTime,
    DuplicateId,
}

impl fmt::Display for TemporalIntervalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTime => "时间区间必须有限且不能反向",
            Self::DuplicateId => "时间区间索引稳定 ID 重复",
        })
    }
}

impl From<IntervalTreeError> for TemporalIntervalError {
    fn from(value: IntervalTreeError) -> Self {
        match value {
            IntervalTreeError::DuplicateId => Self::DuplicateId,
            IntervalTreeError::NonFiniteInterval => Self::InvalidTime,
        }
    }
}

/// 保存稳定 ID 与有限闭时间窗的不可变查询索引。
#[derive(Debug, Clone)]
pub struct TemporalIntervalIndex<I> {
    tree: IntervalTree<I>,
}

impl<I: Ord + Clone> TemporalIntervalIndex<I> {
    /// 以时间窗构建确定性的 centered interval tree。
    pub fn build(
        entries: impl IntoIterator<Item = (I, TimeInterval)>,
    ) -> Result<Self, TemporalIntervalError> {
        let mut converted = entries
            .into_iter()
            .map(|(id, interval)| {
                let scalar =
                    Interval64::new(f64::from(interval.start()), f64::from(interval.end()))
                        .map_err(|_| TemporalIntervalError::InvalidTime)?;
                Ok((id, scalar))
            })
            .collect::<Result<Vec<_>, TemporalIntervalError>>()?;
        converted.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(Self {
            tree: IntervalTree::build(converted)?,
        })
    }

    /// 查询指定时间点处于有效状态的全部稳定 ID。
    pub fn query_time(&self, time: f32) -> Result<Vec<&I>, TemporalIntervalError> {
        if !time.is_finite() {
            return Err(TemporalIntervalError::InvalidTime);
        }
        Ok(self.tree.query_parameter(f64::from(time)))
    }

    /// 查询与闭时间窗相交的全部稳定 ID。
    pub fn query_interval(&self, interval: TimeInterval) -> Vec<&I> {
        let scalar = Interval64::new(f64::from(interval.start()), f64::from(interval.end()))
            .expect("TimeInterval 构造器保证有限且有序");
        self.tree.query_interval(scalar)
    }

    /// 返回稳定 ID 的时间窗。
    pub fn interval(&self, id: &I) -> Option<TimeInterval> {
        let interval = self.tree.interval(id)?;
        TimeInterval::new(interval.lower() as f32, interval.upper() as f32).ok()
    }

    pub fn len(&self) -> usize {
        self.tree.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tree.is_empty()
    }
    pub fn node_count(&self) -> usize {
        self.tree.node_count()
    }
}
