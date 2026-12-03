use core::fmt;

/// 松散 Octree 配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OctreeOptions {
    /// 最大树深度。
    pub max_depth: u32,
    /// 节点触发细分前允许的最大条目数。
    pub max_entries: usize,
    /// 子节点包围盒放大系数，必须位于 `[1, 2]`。
    pub looseness: f32,
}

impl OctreeOptions {
    pub(crate) fn validate(self) -> Result<Self, OctreeError> {
        if self.max_depth == 0
            || self.max_entries == 0
            || !self.looseness.is_finite()
            || !(1.0..=2.0).contains(&self.looseness)
        {
            Err(OctreeError::InvalidConfiguration)
        } else {
            Ok(self)
        }
    }
}

impl Default for OctreeOptions {
    fn default() -> Self {
        Self {
            max_depth: 12,
            max_entries: 16,
            looseness: 1.5,
        }
    }
}

/// Octree 操作错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OctreeError {
    InvalidConfiguration,
    InvalidBounds,
    OutsideRoot,
    DuplicateId,
    MissingId,
}

impl fmt::Display for OctreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidConfiguration => "Octree 配置无效",
            Self::InvalidBounds => "Octree 包围盒无效",
            Self::OutsideRoot => "Octree 条目超出根范围",
            Self::DuplicateId => "Octree 稳定 ID 已存在",
            Self::MissingId => "Octree 稳定 ID 不存在",
        })
    }
}
