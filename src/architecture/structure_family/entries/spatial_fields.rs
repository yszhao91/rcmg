//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const SPATIAL_VOXEL_FIELD: F = f!(
    "spatial.voxel_field",
    "体素与距离场索引",
    D::SpatialVoxel,
    "rcmg-spatial",
    A::Derived,
    U::Incremental,
    M::Planned,
    SPATIAL_CATALOG,
    Partial,
    // SVO/DAG规划的射线能力必须在原族合同中可表达；不升级已有体素后端。
    &[
        C::BoundsRange,
        C::RayCast,
        C::PointLocation,
        C::OutOfCoreAccess,
    ],
    &[
        "Sparse Voxel Octree",
        "Voxel DAG",
        "SDF Block Index",
        "TSDF Block Index",
        "NanoVDB Adapter",
    ],
    "扫描重建、晶格、拓扑优化、距离场",
);

pub(super) const SPATIAL_TEMPORAL: F = f!(
    "spatial.temporal",
    "时间与运动索引",
    D::SpatialTemporal,
    "rcmg-spatial",
    A::Derived,
    U::Kinetic,
    M::Planned,
    SPATIAL_CATALOG,
    Partial,
    &[
        C::TimeWindow,
        C::BoundsRange,
        C::Nearest,
        C::PairBroadPhase,
        C::IntervalStabbing,
        C::Refit,
    ],
    &[
        "Temporal BVH",
        "Kinetic Tree",
        "Trajectory Index",
        "Time Interval Index",
        "Event Calendar",
    ],
    "连续碰撞、机构扫掠、运动包络",
);

pub(super) const SPATIAL_SPACE_PARTITION: F = f!(
    "spatial.space_partition",
    "空间分割与分类",
    D::SpatialLocation,
    "rcmg-spatial",
    A::Derived,
    U::ImmutableBuild,
    M::Partial,
    SPATIAL_CATALOG,
    Registered,
    &[
        C::BoundsRange,
        C::RayCast,
        C::PointLocation,
        C::OutOfCoreAccess,
    ],
    &["Plane BSP", "Triangle BSP", "Solid BSP", "Cell/Portal"],
    "剖切、布尔分类、可见性、分区加载",
);

pub(super) const SPATIAL_ORDERING: F = f!(
    "spatial.ordering",
    "空间排序",
    D::SpatialHierarchy,
    "rcmg-spatial",
    A::Derived,
    U::ImmutableBuild,
    M::Planned,
    SPATIAL_CATALOG,
    Partial,
    &[C::BoundsRange, C::SpatialOrdering, C::OutOfCoreAccess],
    &["Morton", "Hilbert", "Peano", "Linear Octree"],
    "LBVH、GPU 批处理、缓存布局、分页",
);

pub(super) const SPATIAL_OUT_OF_CORE: F = f!(
    "spatial.out_of_core",
    "外存空间层次",
    D::PersistentStorage,
    "rcmg-spatial",
    A::Derived,
    U::Versioned,
    M::Planned,
    SPATIAL_CATALOG,
    Partial,
    &[C::BoundsRange, C::RayCast, C::OutOfCoreAccess],
    &[
        "Paged B-Tree",
        "Paged R-Tree",
        "Chunk Hierarchy",
        "HLOD DAG",
    ],
    "超大装配、BIM、按需加载、远程协作",
);
