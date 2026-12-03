use core::fmt;

/// Packed R-Tree 的节点扇出参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackedRTreeOptions {
    /// 叶节点条目数和分支子节点数的共同上限。
    pub max_children: usize,
}

impl Default for PackedRTreeOptions {
    fn default() -> Self {
        Self { max_children: 16 }
    }
}

impl PackedRTreeOptions {
    pub(super) fn validate(self) -> Result<Self, PackedRTreeError> {
        if self.max_children >= 2 {
            Ok(self)
        } else {
            Err(PackedRTreeError::InvalidOptions)
        }
    }
}

/// Packed R-Tree 构建错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackedRTreeError {
    InvalidOptions,
    InvalidBounds,
    DuplicateId,
}

impl fmt::Display for PackedRTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "Packed R-Tree 节点扇出必须至少为 2",
            Self::InvalidBounds => "Packed R-Tree 包围盒无效",
            Self::DuplicateId => "Packed R-Tree 稳定 ID 重复",
        })
    }
}
