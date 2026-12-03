//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const ORDERING_MORTON: SpatialStructureDescriptor = entry!(
    "ordering.morton",
    F::SpatialOrdering,
    M::Implemented,
    D::Three,
    U::ImmutableBuild,
    &[Q::SpatialOrdering, Q::Streaming],
    Some("spatial_ordering"),
    "二维/三维可逆位交错、有界量化和稳定 ID 确定性排序",
    "局部性弱于 Hilbert，三维编码每轴最多 21 位且连续坐标依赖量化边界",
    "LBVH、GPU 批处理、点云和分块",
);

pub(super) const ORDERING_HILBERT: SpatialStructureDescriptor = entry!(
    "ordering.hilbert",
    F::SpatialOrdering,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::SpatialOrdering, Q::Streaming],
    None,
    "空间局部性较强",
    "编码和高维实现复杂",
    "分页 R-Tree、磁盘布局、缓存优化",
);

pub(super) const ORDERING_LINEAR_OCTREE: SpatialStructureDescriptor = entry!(
    "ordering.linear_octree",
    F::SpatialOrdering,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::BoundsOverlap, Q::SpatialOrdering, Q::Streaming],
    None,
    "无指针布局、GPU 和磁盘友好",
    "更新通常需要批量重排",
    "大点云、体素和场景流式加载",
);
