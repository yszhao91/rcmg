//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const BROAD_PHASE_DYNAMIC_AABB_TREE: SpatialStructureDescriptor = entry!(
    "broad_phase.dynamic_aabb_tree",
    F::DynamicBroadPhase,
    M::Implemented,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::RayCast, Q::CandidatePairs],
    Some("dynamic_aabb_tree"),
    "频繁移动、插删和 fat AABB 更新",
    "树质量需要轮转或周期重建",
    "交互拖动、运动装配、碰撞宽相",
);

pub(super) const BROAD_PHASE_SWEEP_AND_PRUNE: SpatialStructureDescriptor = entry!(
    "broad_phase.sweep_and_prune",
    F::DynamicBroadPhase,
    M::Implemented,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::CandidatePairs],
    Some("sweep_and_prune"),
    "时间相干运动下更新和候选对高效",
    "高速乱序或各向同性分布会退化",
    "机构动画、连续拖动、物理宽相",
);

pub(super) const BROAD_PHASE_UNIFORM_GRID: SpatialStructureDescriptor = entry!(
    "broad_phase.uniform_grid",
    F::DynamicBroadPhase,
    M::Implemented,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::CandidatePairs, Q::Radius],
    Some("uniform_grid"),
    "均匀分布、高动态数据常数低",
    "尺度跨度大或聚簇数据会退化",
    "粒子、局部吸附、规则场景",
);

pub(super) const BROAD_PHASE_HIERARCHICAL_GRID: SpatialStructureDescriptor = entry!(
    "broad_phase.hierarchical_grid",
    F::DynamicBroadPhase,
    M::Planned,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::CandidatePairs, Q::Radius],
    None,
    "处理多尺度对象并保留网格更新优势",
    "层级选择和跨层去重复杂",
    "多尺度装配、混合尺寸碰撞体",
);

pub(super) const BROAD_PHASE_SPATIAL_HASH: SpatialStructureDescriptor = entry!(
    "broad_phase.spatial_hash",
    F::DynamicBroadPhase,
    M::Planned,
    D::Three,
    U::Incremental,
    &[Q::BoundsOverlap, Q::CandidatePairs, Q::Radius],
    None,
    "规划为按占用分配的空间哈希桶",
    "尚无哈希桶实现；现有UniformGridIndex使用BTreeMap，不是空间哈希",
    "流式点云、无界工作区",
);
