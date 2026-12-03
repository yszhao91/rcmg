use core::fmt;

/// 动态 R*-Tree 的容量、填充率与强制重插比例。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RStarTreeOptions {
    pub max_children: usize,
    pub min_fill: f32,
    pub reinsertion_fraction: f32,
}

impl Default for RStarTreeOptions {
    fn default() -> Self {
        Self {
            max_children: 12,
            min_fill: 0.40,
            reinsertion_fraction: 0.30,
        }
    }
}

impl RStarTreeOptions {
    pub(super) fn validate(self) -> Result<Self, RStarTreeError> {
        if self.max_children < 4
            || !self.min_fill.is_finite()
            || !(0.30..=0.50).contains(&self.min_fill)
            || !self.reinsertion_fraction.is_finite()
            || !(0.0..0.50).contains(&self.reinsertion_fraction)
        {
            Err(RStarTreeError::InvalidOptions)
        } else {
            Ok(self)
        }
    }

    pub(super) fn minimum(self) -> usize {
        ((self.max_children as f32 * self.min_fill).ceil() as usize).max(2)
    }
}

/// R*-Tree 输入与维护错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RStarTreeError {
    InvalidOptions,
    InvalidBounds,
    DuplicateId,
    MissingId,
}

impl fmt::Display for RStarTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "R*-Tree 参数无效",
            Self::InvalidBounds => "R*-Tree 包围盒无效",
            Self::DuplicateId => "R*-Tree 稳定 ID 重复",
            Self::MissingId => "R*-Tree 稳定 ID 不存在",
        })
    }
}
