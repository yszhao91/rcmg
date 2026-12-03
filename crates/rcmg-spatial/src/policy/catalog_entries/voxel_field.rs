//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const VOXEL_SPARSE_OCTREE: SpatialStructureDescriptor = entry!(
    "voxel.sparse_octree",
    F::VoxelField,
    M::Experimental,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::PointLocation, Q::Streaming],
    Some("sparse_voxel_octree"),
    "稀疏层级占据与局部细化直接",
    "深度、平衡和空节点预算尚无实现",
    "占据体素、局部布尔和扫描重建",
);

pub(super) const VOXEL_SVO: SpatialStructureDescriptor = entry!(
    "voxel.svo",
    F::VoxelField,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::BoundsOverlap, Q::RayCast, Q::PointLocation, Q::Streaming],
    None,
    "紧凑层级适合射线遍历和按块传输",
    "动态修改和属性更新成本较高",
    "大型体数据、可视化和粗精混合查询",
);

pub(super) const VOXEL_DAG: SpatialStructureDescriptor = entry!(
    "voxel.dag",
    F::VoxelField,
    M::Planned,
    D::Three,
    U::Versioned,
    &[Q::BoundsOverlap, Q::RayCast, Q::PointLocation, Q::Streaming],
    None,
    "重复子树共享可显著压缩规则体数据",
    "编辑、引用计数和确定性规范化复杂",
    "重复晶格、制造填充和只读体场",
);

pub(super) const VOXEL_NARROW_BAND_SDF_BLOCKS: SpatialStructureDescriptor = entry!(
    "voxel.narrow_band_sdf_blocks",
    F::VoxelField,
    M::Experimental,
    D::Three,
    U::Incremental,
    &[Q::PointLocation, Q::Streaming],
    Some("sparse_voxel"),
    "只保存表面附近距离块并支持局部更新",
    "当前仅支持已知样本查询与局部三线性插值，误差界、重初始化和材料界面尚无实现",
    "混合建模、局部距离缓存和拓扑优化预处理",
);
