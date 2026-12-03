use alloc::vec::Vec;
use core::fmt;
use rcmg_scalar::Interval64;

/// 参数区间索引的构建错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalTreeError {
    DuplicateId,
    NonFiniteInterval,
}

impl fmt::Display for IntervalTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::DuplicateId => "Interval Tree 稳定 ID 重复",
            Self::NonFiniteInterval => "Interval Tree 只接受有限参数区间",
        })
    }
}

#[derive(Debug, Clone)]
pub(super) struct IntervalTreeNode {
    pub center: f64,
    pub hull: Interval64,
    pub by_lower: Vec<usize>,
    pub by_upper: Vec<usize>,
    pub left: Option<usize>,
    pub right: Option<usize>,
}
