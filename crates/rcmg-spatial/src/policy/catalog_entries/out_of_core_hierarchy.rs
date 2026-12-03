//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const OUT_OF_CORE_PAGED_BTREE: SpatialStructureDescriptor = entry!(
    "out_of_core.paged_btree",
    F::OutOfCoreHierarchy,
    M::Planned,
    D::Arbitrary,
    U::Versioned,
    &[Q::OrthogonalRange, Q::Streaming],
    None,
    "页式索引、快照和磁盘访问成熟",
    "空间查询需结合排序键或 R-Tree",
    "超大装配元数据、版本化块目录",
);

pub(super) const OUT_OF_CORE_CHUNK_HIERARCHY: SpatialStructureDescriptor = entry!(
    "out_of_core.chunk_hierarchy",
    F::OutOfCoreHierarchy,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::BoundsOverlap, Q::RayCast, Q::Streaming],
    None,
    "分块、预算加载和派生缓存边界清晰",
    "分块边界和跨块引用需要稳定协议",
    "超大装配、BIM、远程协作",
);

pub(super) const OUT_OF_CORE_RTREE: SpatialStructureDescriptor = entry!(
    "out_of_core.rtree",
    F::OutOfCoreHierarchy,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::BoundsOverlap, Q::OrthogonalRange, Q::Streaming],
    None,
    "直接支持分页空间范围查询",
    "写放大和节点重叠需长期维护",
    "磁盘场景索引、工厂模型",
);

pub(super) const OUT_OF_CORE_HLOD_DAG: SpatialStructureDescriptor = entry!(
    "out_of_core.hlod_dag",
    F::OutOfCoreHierarchy,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::BoundsOverlap, Q::RayCast, Q::Streaming],
    None,
    "几何复用、误差驱动 LOD 和按需加载",
    "构建管线和稳定引用映射复杂",
    "大装配显示、选择代理、网络流式传输",
);
