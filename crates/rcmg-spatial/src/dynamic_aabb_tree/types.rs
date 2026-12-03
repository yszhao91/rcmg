use core::fmt;

/// 动态 AABB Tree 的 fat bounds 与维护参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicAabbTreeOptions {
    /// 每个精确包围盒向外扩张的固定距离，降低小幅移动导致的重插次数。
    pub fat_margin: f32,
}

impl Default for DynamicAabbTreeOptions {
    fn default() -> Self {
        Self { fat_margin: 0.1 }
    }
}

impl DynamicAabbTreeOptions {
    pub(super) fn validate(self) -> Result<Self, DynamicAabbTreeError> {
        if self.fat_margin.is_finite() && self.fat_margin >= 0.0 {
            Ok(self)
        } else {
            Err(DynamicAabbTreeError::InvalidOptions)
        }
    }
}

/// 动态树输入或更新错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicAabbTreeError {
    InvalidOptions,
    InvalidBounds,
    DuplicateId,
    MissingId,
}

impl fmt::Display for DynamicAabbTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "Dynamic AABB Tree 参数无效",
            Self::InvalidBounds => "Dynamic AABB Tree 包围盒无效",
            Self::DuplicateId => "Dynamic AABB Tree 稳定 ID 重复",
            Self::MissingId => "Dynamic AABB Tree 稳定 ID 不存在",
        })
    }
}
