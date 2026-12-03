//! # rcmg-spatial
//!
//! 空间数据结构与算法模块，按查询语义、数据分布、更新模式和生命周期选择后端。
//!
//! ## 功能模块
//!
//! - 包围体层次、度量邻域、正交范围和动态宽相
//! - 空间分割、点定位、参数域、空间排序和时空加速
//! - 超大模型的分页、分块与流式层次路线图
//!
//! ## 示例
//!
//! ```
//! use rcmg_geometry::AABB;
//! use rcmg_core::XYZ;
//!
//! let aabb = AABB::from_min_max(
//!     XYZ::new(-1.0, -1.0, -1.0),
//!     XYZ::new(1.0, 1.0, 1.0),
//! );
//!
//! let point = XYZ::new(0.5, 0.5, 0.5);
//! assert!(aabb.contains_point(point));
//! ```

#![no_std]

extern crate alloc;

/// 根据负载画像选择后端的类型化空间索引。
pub mod adaptive;
/// BSP tree implementation
pub mod bsp_tree;
pub mod bvh;
/// 支持频繁插删和移动的动态 AABB 层次。
pub mod dynamic_aabb_tree;
pub mod event_calendar;
/// 曲线曲面参数域区间索引。
pub mod interval_tree;
/// K-D Tree spatial indexing structure
pub mod kdtree;
/// 动态松散八叉树。
pub mod octree;
/// 静态高扇出正交范围索引。
pub mod packed_rtree;
/// 曲线与曲面 Patch 的精确参数域索引。
pub mod parameter_domain;
/// 通用平面二叉空间分区树。
pub mod plane_bsp;
/// 空间索引负载选择与生命周期策略。
pub mod policy;
/// 面向场景适配器的能力型空间索引接口。
pub mod ports;
/// 草图、工程图和二维投影的范围查询端口。
pub mod ports_2d;
/// 区间及曲线曲面参数域查询端口。
pub mod ports_domain;
/// 二维动态范围查询 Quadtree。
pub mod quadtree;
/// 实际访问/候选额度，供语义查询在多级原索引间共享。
pub mod query_work;
/// 支持强制重插和 CondenseTree 的动态 R*-Tree。
pub mod rstar_tree;
/// 稀疏体素 brick map 与窄带有符号距离场。
pub mod sparse_voxel;
/// 固定叶深度、可剪枝的 Sparse Voxel Octree。
pub mod sparse_voxel_octree;
/// Morton 编码、量化与确定性空间排序。
pub mod spatial_ordering;
/// 时间相干动态对象的 Sweep-and-Prune 宽相。
pub mod sweep_and_prune;
pub mod swept_bvh;
pub mod temporal_interval;
/// Triangle splitting algorithm
pub mod triangle_split;
/// 无限均匀网格与空间哈希。
pub mod uniform_grid;
/// 一般度量空间的静态精确邻近索引。
pub mod vp_tree;

// 重新导出 rcmg-geometry 的统一类型（推荐使用）
pub use adaptive::{
    AdaptiveBoundsBackendPort, AdaptiveBoundsError, AdaptiveBoundsFactoryInput,
    AdaptiveBoundsIndex, AdaptiveBoundsOptions, AdaptivePartitionError, AdaptivePartitionIndex,
    AdaptivePointBackendPort, AdaptivePointError, AdaptivePointFactoryInput, AdaptivePointIndex,
    AdaptivePointOptions, BoundsBackendMutation, PointBackendMutation, PointEntryRef,
    PointQueryHit,
};
pub use bsp_tree::{
    BSPNode, BSPTree, BspPlane, PointClassification, Triangle, TriangleClassification,
};
pub use bvh::{
    BVH, BVHNode, BvhBuildOptions, BvhBuildStrategy, BvhIndex, BvhIndexError, SpatialPrimitive,
};
pub use dynamic_aabb_tree::{DynamicAabbTree, DynamicAabbTreeError, DynamicAabbTreeOptions};
pub use event_calendar::{EventCalendarError, EventTime, EventTimeWindow, KineticEventCalendar};
pub use interval_tree::{IntervalTree, IntervalTreeError};
pub use kdtree::{EuclideanMetric, KDTree, KdEntry, KdMetric, KdPoint, KdTree, KdTreeError};
pub use octree::{OctreeError, OctreeIndex, OctreeOptions};
pub use packed_rtree::{PackedRTree, PackedRTreeError, PackedRTreeOptions};
pub use parameter_domain::{
    CurveParameterIndex, ParameterDomainError, SurfaceParameterIndex, SurfaceParameterPatch,
};
pub use plane_bsp::{
    PlaneBspBuildError, PlaneBspBuildReport, PlaneBspNode, PlaneBspOptions, PlaneBspTree,
    PlanePartitionPrimitive, PlaneRelation, PlaneSplit,
};
pub use policy::{
    MetricIndexKind, MetricIndexPlan, MetricIndexSelector, MetricMutationPattern, MetricQueryMix,
    MetricSelectionError, MetricSelectionPolicy, MetricSelectionReason, MetricSpaceKind,
    MetricWorkloadProfile, SPATIAL_LEAF_STRUCTURE_CATALOG, SPATIAL_STRUCTURE_CATALOG,
    SpatialCacheAction, SpatialCacheDecision, SpatialCacheReason, SpatialChangeSet,
    SpatialDimensionality, SpatialDistribution, SpatialIndexHealth, SpatialIndexKind,
    SpatialIndexPlan, SpatialIndexSelector, SpatialIndexStamp, SpatialLifecyclePolicy,
    SpatialMaintenanceAction, SpatialMaintenanceDecision, SpatialMaintenanceReason,
    SpatialMutationPattern, SpatialOptimizationPriority, SpatialPrimitiveKind, SpatialProfileError,
    SpatialQueryCapability, SpatialQueryKind, SpatialQueryMix, SpatialRuntimePlan,
    SpatialSelectionReason, SpatialSourceRevision, SpatialStructureDescriptor,
    SpatialStructureFamily, SpatialStructureMaturity, SpatialStructureRequirements,
    SpatialStructureUpdateModel, SpatialUpdateStrategy, SpatialWorkloadProfile,
    spatial_structure_descriptor, spatial_structures,
};
pub use ports::{
    BoundsQueryIndex, CandidatePairIndex, PartitionQueryIndex, PointQueryIndex, SpatialIndexView,
    SpatialStructureView,
};
pub use ports_2d::RangeQueryIndex2D;
pub use ports_domain::{IntervalQueryIndex, SurfaceParameterQueryIndex};
pub use quadtree::{QuadtreeError, QuadtreeIndex, QuadtreeOptions};
pub use rcmg_geometry::AABB;
pub use rstar_tree::{RStarTree, RStarTreeError, RStarTreeOptions};
pub use sparse_voxel::{
    NarrowBandSdf, NarrowBandSdfError, NarrowBandSdfSample, SparseVoxelError, SparseVoxelField,
    VoxelBrickCoordinate, VoxelCoordinate,
};
pub use sparse_voxel_octree::{
    SparseVoxelOctree, SparseVoxelOctreeError, VoxelOctreeBounds, VoxelOctreeCoordinate,
};
pub use spatial_ordering::{
    MORTON_3D_AXIS_BITS, MORTON_3D_AXIS_MAX, MortonCode2, MortonCode3, MortonCoordinates2,
    MortonCoordinates3, MortonEntry, MortonError, MortonQuantizer3, order_points_by_morton,
};
pub use sweep_and_prune::{
    SweepAndPruneError, SweepAndPruneIndex, SweepAndPruneOptions, SweepAxis,
};
pub use swept_bvh::{SweptBounds, SweptBvhError, SweptBvhIndex, TimeInterval};
pub use temporal_interval::{TemporalIntervalError, TemporalIntervalIndex};
pub use triangle_split::{SplitResult, split_triangle};
pub use uniform_grid::{GridCellKey, UniformGridError, UniformGridIndex, UniformGridOptions};
pub use vp_tree::{VpMetric, VpNeighbour, VpTree, VpTreeError};
