use core::fmt;
use rcmg_core::XYZ;

/// 确定性的三维网格单元键。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridCellKey {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// 均匀网格配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UniformGridOptions {
    pub origin: XYZ<f32>,
    pub cell_size: f32,
    pub max_cells_per_entry: usize,
    pub max_cells_per_query: usize,
}

impl UniformGridOptions {
    pub(crate) fn validate(self) -> Result<Self, UniformGridError> {
        if !self.cell_size.is_finite()
            || self.cell_size <= 0.0
            || !self.origin.x.is_finite()
            || !self.origin.y.is_finite()
            || !self.origin.z.is_finite()
            || self.max_cells_per_entry == 0
            || self.max_cells_per_query == 0
        {
            Err(UniformGridError::InvalidConfiguration)
        } else {
            Ok(self)
        }
    }
}

impl Default for UniformGridOptions {
    fn default() -> Self {
        Self {
            origin: XYZ::ZERO,
            cell_size: 1.0,
            max_cells_per_entry: 4_096,
            max_cells_per_query: 262_144,
        }
    }
}

/// 均匀网格操作错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniformGridError {
    InvalidConfiguration,
    InvalidBounds,
    DuplicateId,
    MissingId,
    EntryCellBudgetExceeded,
    QueryCellBudgetExceeded,
}

impl fmt::Display for UniformGridError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidConfiguration => "均匀网格配置无效",
            Self::InvalidBounds => "均匀网格包围盒无效",
            Self::DuplicateId => "均匀网格稳定 ID 已存在",
            Self::MissingId => "均匀网格稳定 ID 不存在",
            Self::EntryCellBudgetExceeded => "条目跨越的网格单元数量超过预算",
            Self::QueryCellBudgetExceeded => "查询跨越的网格单元数量超过预算",
        })
    }
}
