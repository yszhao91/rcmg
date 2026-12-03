use core::fmt;

/// 松散 Quadtree 的容量、深度和松散度参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadtreeOptions {
    pub max_entries: usize,
    /// 相对初始或最近重建根的细分层预算；cover_root 保留旧层号，新增祖先不计入。
    /// 因而包裹扩张后，完整查询路径可以比此值更深，旧分区不会被裁剪或重分配。
    pub max_depth: u16,
    /// 子节点实际接纳范围相对紧范围的比例，必须不小于 1。
    pub looseness: f32,
}

impl Default for QuadtreeOptions {
    fn default() -> Self {
        Self {
            max_entries: 12,
            max_depth: 12,
            looseness: 1.25,
        }
    }
}

impl QuadtreeOptions {
    pub(super) fn validate(self) -> Result<Self, QuadtreeError> {
        if self.max_entries == 0
            || self.max_depth == 0
            || !self.looseness.is_finite()
            || self.looseness < 1.0
        {
            Err(QuadtreeError::InvalidOptions)
        } else {
            Ok(self)
        }
    }
}

/// 二维范围索引输入与维护错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuadtreeError {
    InvalidOptions,
    InvalidBounds,
    OutsideRoot,
    DuplicateId,
    MissingId,
}

impl fmt::Display for QuadtreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "Quadtree 参数无效",
            Self::InvalidBounds => "Quadtree 二维包围盒无效",
            Self::OutsideRoot => "Quadtree 条目超出根范围",
            Self::DuplicateId => "Quadtree 稳定 ID 重复",
            Self::MissingId => "Quadtree 稳定 ID 不存在",
        })
    }
}
