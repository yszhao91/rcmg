use core::fmt;

/// Sweep-and-Prune 使用的主扫描轴。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepAxis {
    Auto,
    X,
    Y,
    Z,
}

/// Sweep-and-Prune 构建参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SweepAndPruneOptions {
    pub axis: SweepAxis,
}

impl Default for SweepAndPruneOptions {
    fn default() -> Self {
        Self {
            axis: SweepAxis::Auto,
        }
    }
}

/// Sweep-and-Prune 输入与维护错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepAndPruneError {
    InvalidBounds,
    DuplicateId,
    MissingId,
}

impl fmt::Display for SweepAndPruneError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidBounds => "Sweep-and-Prune 包围盒无效",
            Self::DuplicateId => "Sweep-and-Prune 稳定 ID 重复",
            Self::MissingId => "Sweep-and-Prune 稳定 ID 不存在",
        })
    }
}
