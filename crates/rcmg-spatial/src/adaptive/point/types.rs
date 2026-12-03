use core::fmt;

use rcmg_core::XYZ;

use crate::policy::SpatialCatalogSelectionError;
use crate::{
    KdTreeError, SpatialIndexKind, SpatialPrimitiveKind, SpatialProfileError, UniformGridError,
    UniformGridOptions,
};

/// 自适应点索引的构建参数。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AdaptivePointOptions {
    /// 高频动态邻域负载使用的均匀网格参数。
    pub uniform_grid: UniformGridOptions,
}

/// 自适应点索引错误。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdaptivePointError {
    /// 负载画像自身无效。
    Profile(SpatialProfileError),
    /// 统一目录没有找到兼容且已装配的点后端。
    CatalogSelection(SpatialCatalogSelectionError),
    /// 画像描述的 primitive 不是点。
    IncompatiblePrimitiveKind(SpatialPrimitiveKind),
    /// 当前点语义门面不支持选择出的后端。
    UnsupportedIndex(SpatialIndexKind),
    /// 目录选择结果尚未接入旧运行时载体。
    UnsupportedBackend(&'static str),
    /// 稳定 ID 重复。
    DuplicateId,
    /// 稳定 ID 不存在。
    MissingId,
    /// 查询参数无效。
    InvalidQuery(&'static str),
    /// 内部稳定 ID 映射损坏。
    InternalInvariant(&'static str),
    /// KD-tree 构建失败。
    KdTree(KdTreeError),
    /// 均匀网格操作失败。
    UniformGrid(UniformGridError),
}

impl fmt::Display for AdaptivePointError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(error) => write!(formatter, "空间负载画像无效: {error}"),
            Self::CatalogSelection(error) => write!(formatter, "点目录选择失败: {error:?}"),
            Self::IncompatiblePrimitiveKind(kind) => {
                write!(formatter, "点索引门面不接受 {kind:?} primitive")
            }
            Self::UnsupportedIndex(kind) => write!(formatter, "点索引门面不支持 {kind:?} 后端"),
            Self::UnsupportedBackend(id) => write!(formatter, "点索引门面未装配 {id} 后端"),
            Self::DuplicateId => formatter.write_str("点索引稳定 ID 重复"),
            Self::MissingId => formatter.write_str("点索引稳定 ID 不存在"),
            Self::InvalidQuery(reason) => write!(formatter, "点查询无效: {reason}"),
            Self::InternalInvariant(reason) => write!(formatter, "点索引内部约束失败: {reason}"),
            Self::KdTree(error) => write!(formatter, "KD-tree 操作失败: {error}"),
            Self::UniformGrid(error) => write!(formatter, "Uniform Grid 操作失败: {error}"),
        }
    }
}

impl From<SpatialProfileError> for AdaptivePointError {
    fn from(value: SpatialProfileError) -> Self {
        Self::Profile(value)
    }
}

impl From<SpatialCatalogSelectionError> for AdaptivePointError {
    fn from(value: SpatialCatalogSelectionError) -> Self {
        Self::CatalogSelection(value)
    }
}

impl From<KdTreeError> for AdaptivePointError {
    fn from(value: KdTreeError) -> Self {
        Self::KdTree(value)
    }
}

impl From<UniformGridError> for AdaptivePointError {
    fn from(value: UniformGridError) -> Self {
        Self::UniformGrid(value)
    }
}

/// 点查询命中，距离字段始终采用距离平方，避免查询热路径开方。
#[derive(Debug, Clone, Copy)]
pub struct PointQueryHit<'a, I> {
    /// 领域稳定 ID。
    pub id: &'a I,
    /// 被索引的空间点。
    pub point: XYZ<f32>,
    /// 查询点到命中点的欧氏距离平方。
    pub distance_squared: f32,
}

/// 不携带距离的点范围查询结果。
#[derive(Debug, Clone, Copy)]
pub struct PointEntryRef<'a, I> {
    /// 领域稳定 ID。
    pub id: &'a I,
    /// 被索引的空间点。
    pub point: XYZ<f32>,
}
