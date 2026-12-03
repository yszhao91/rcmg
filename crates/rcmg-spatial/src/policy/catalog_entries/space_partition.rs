//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const PARTITION_PLANE_BSP: SpatialStructureDescriptor = entry!(
    "partition.plane_bsp",
    F::SpacePartition,
    M::Implemented,
    D::Three,
    U::ImmutableBuild,
    &[Q::PlaneClassification, Q::PointLocation],
    Some("plane_bsp"),
    "按解析平面分类并保留分割报告",
    "几何变化通常要求重建",
    "剖切、布尔候选、空间分类",
);

pub(super) const PARTITION_TRIANGLE_BSP: SpatialStructureDescriptor = entry!(
    "partition.triangle_bsp",
    F::SpacePartition,
    M::Partial,
    D::Three,
    U::ImmutableBuild,
    &[Q::RayCast, Q::PlaneClassification, Q::PointLocation],
    Some("bsp_tree"),
    "三角片分类路径直接",
    "属于兼容实现，不应成为精确 B-Rep 权威结构",
    "旧网格布尔、诊断工具",
);

pub(super) const PARTITION_SOLID_BSP: SpatialStructureDescriptor = entry!(
    "partition.solid_bsp",
    F::SpacePartition,
    M::Planned,
    D::Three,
    U::ImmutableBuild,
    &[Q::PlaneClassification, Q::PointLocation, Q::BoundsOverlap],
    None,
    "适合实体集合运算和空间单元分类",
    "精确退化处理与树膨胀困难",
    "正则布尔、空间分割",
);

pub(super) const PARTITION_CELL_PORTAL: SpatialStructureDescriptor = entry!(
    "partition.cell_portal",
    F::SpacePartition,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::PointLocation, Q::Streaming],
    None,
    "显式 cell/portal/PVS 邻接",
    "构建依赖稳健空间分解",
    "大型厂房、可见性、分区加载",
);
