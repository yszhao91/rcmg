use core::fmt;

use crate::policy::SpatialCatalogSelectionError;
use crate::{
    AABB, DynamicAabbTreeError, DynamicAabbTreeOptions, OctreeError, OctreeOptions,
    PackedRTreeError, PackedRTreeOptions, RStarTreeError, RStarTreeOptions, SpatialIndexKind,
    SpatialPrimitiveKind, SpatialProfileError, UniformGridError, UniformGridOptions,
};

/// 自适应包围盒索引的后端构建参数。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AdaptiveBoundsOptions {
    /// Octree 所需的稳定有限根范围，其他后端忽略该字段。
    pub root_bounds: Option<AABB>,
    pub octree: OctreeOptions,
    pub uniform_grid: UniformGridOptions,
    pub dynamic_tree: DynamicAabbTreeOptions,
    pub packed_rtree: PackedRTreeOptions,
    pub rstar_tree: RStarTreeOptions,
}

/// 自适应包围盒索引的类型化错误。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdaptiveBoundsError {
    Profile(SpatialProfileError),
    CatalogSelection(SpatialCatalogSelectionError),
    IncompatiblePrimitiveKind(SpatialPrimitiveKind),
    UnsupportedIndex(SpatialIndexKind),
    UnsupportedBackend(&'static str),
    BackendBuildRejected {
        backend_id: &'static str,
        reason: &'static str,
    },
    MissingRootBounds,
    DuplicateId,
    MissingId,
    InvalidQuery(&'static str),
    QueryWork(crate::query_work::SpatialQueryWorkError),
    InternalInvariant(&'static str),
    Octree(OctreeError),
    UniformGrid(UniformGridError),
    DynamicAabbTree(DynamicAabbTreeError),
    PackedRTree(PackedRTreeError),
    RStarTree(RStarTreeError),
}

impl fmt::Display for AdaptiveBoundsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(error) => write!(formatter, "空间负载画像无效: {error}"),
            Self::CatalogSelection(error) => write!(formatter, "空间目录选择失败: {error:?}"),
            Self::IncompatiblePrimitiveKind(kind) => {
                write!(formatter, "包围盒门面不接受 {kind:?} primitive")
            }
            Self::UnsupportedIndex(kind) => {
                write!(formatter, "包围盒门面不支持 {kind:?} 后端")
            }
            Self::UnsupportedBackend(id) => write!(formatter, "包围盒门面未装配 {id} 后端"),
            Self::BackendBuildRejected { backend_id, reason } => {
                write!(formatter, "空间后端 {backend_id} 拒绝构建: {reason}")
            }
            Self::MissingRootBounds => formatter.write_str("Octree 后端需要有限根范围"),
            Self::DuplicateId => formatter.write_str("空间索引稳定 ID 重复"),
            Self::MissingId => formatter.write_str("空间索引稳定 ID 不存在"),
            Self::InvalidQuery(reason) => write!(formatter, "空间查询无效: {reason}"),
            Self::QueryWork(error) => write!(formatter, "空间有界查询失败: {error}"),
            Self::InternalInvariant(reason) => write!(formatter, "空间索引内部约束失败: {reason}"),
            Self::Octree(error) => write!(formatter, "Octree 操作失败: {error}"),
            Self::UniformGrid(error) => write!(formatter, "Uniform Grid 操作失败: {error}"),
            Self::DynamicAabbTree(error) => {
                write!(formatter, "Dynamic AABB Tree 操作失败: {error}")
            }
            Self::PackedRTree(error) => write!(formatter, "Packed R-Tree 操作失败: {error}"),
            Self::RStarTree(error) => write!(formatter, "R*-Tree 操作失败: {error}"),
        }
    }
}

impl From<SpatialProfileError> for AdaptiveBoundsError {
    fn from(value: SpatialProfileError) -> Self {
        Self::Profile(value)
    }
}

impl From<SpatialCatalogSelectionError> for AdaptiveBoundsError {
    fn from(value: SpatialCatalogSelectionError) -> Self {
        Self::CatalogSelection(value)
    }
}

impl From<OctreeError> for AdaptiveBoundsError {
    fn from(value: OctreeError) -> Self {
        Self::Octree(value)
    }
}

impl From<UniformGridError> for AdaptiveBoundsError {
    fn from(value: UniformGridError) -> Self {
        Self::UniformGrid(value)
    }
}

impl From<DynamicAabbTreeError> for AdaptiveBoundsError {
    fn from(value: DynamicAabbTreeError) -> Self {
        Self::DynamicAabbTree(value)
    }
}

impl From<PackedRTreeError> for AdaptiveBoundsError {
    fn from(value: PackedRTreeError) -> Self {
        Self::PackedRTree(value)
    }
}

impl From<RStarTreeError> for AdaptiveBoundsError {
    fn from(value: RStarTreeError) -> Self {
        Self::RStarTree(value)
    }
}
