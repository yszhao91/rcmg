//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const RANGE_PACKED_RTREE: SpatialStructureDescriptor = entry!(
    "range.packed_rtree",
    F::OrthogonalRange,
    M::Implemented,
    D::Three,
    U::ImmutableBuild,
    &[Q::BoundsOverlap, Q::OrthogonalRange],
    Some("packed_rtree"),
    "静态批量数据紧凑且范围查询稳定",
    "不能原位动态维护",
    "静态大模型、工程图范围查询",
);

pub(super) const RANGE_RSTAR_TREE: SpatialStructureDescriptor = entry!(
    "range.rstar_tree",
    F::OrthogonalRange,
    M::Implemented,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::OrthogonalRange],
    Some("rstar_tree"),
    "动态插删并通过重插降低重叠",
    "更新成本和实现复杂度较高",
    "动态场景、BIM 对象范围查询",
);

pub(super) const RANGE_LOOSE_QUADTREE: SpatialStructureDescriptor = entry!(
    "range.loose_quadtree",
    F::OrthogonalRange,
    M::Implemented,
    D::Two,
    U::Incremental,
    &[Q::BoundsOverlap, Q::OrthogonalRange, Q::PointLocation],
    Some("quadtree"),
    "二维动态范围和点命中",
    "需要有限根范围并处理越界重建",
    "草图、工程图、框选",
);

pub(super) const RANGE_LOOSE_OCTREE: SpatialStructureDescriptor = entry!(
    "range.loose_octree",
    F::OrthogonalRange,
    M::Implemented,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::OrthogonalRange, Q::PointLocation],
    Some("octree"),
    "稀疏有界三维空间增量维护",
    "深度与松散系数影响复制和空节点",
    "装配分区、大场景对象",
);

pub(super) const RANGE_RANGE_TREE: SpatialStructureDescriptor = entry!(
    "range.range_tree",
    F::OrthogonalRange,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::OrthogonalRange],
    None,
    "正交查询具有强理论界",
    "空间占用高且动态维护复杂",
    "高维参数筛选、离线分析",
);

pub(super) const RANGE_HILBERT_RTREE: SpatialStructureDescriptor = entry!(
    "range.hilbert_rtree",
    F::OrthogonalRange,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::BoundsOverlap, Q::OrthogonalRange, Q::Streaming],
    None,
    "空间局部性和分页友好",
    "排序质量依赖量化范围",
    "磁盘空间数据库、超大装配",
);
