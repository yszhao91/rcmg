//! RCMG 空间结构目录数据。
//!
//! 同族结构并非互相替代品。条目明确查询语义、更新模型与限制，调用方不得仅凭名称选树。

use super::catalog::{
    SpatialDimensionality as D, SpatialQueryCapability as Q, SpatialStructureDescriptor,
    SpatialStructureFamily as F, SpatialStructureMaturity as M, SpatialStructureUpdateModel as U,
};

macro_rules! entry {
    (
        $id:expr,
        $family:expr,
        $maturity:expr,
        $dimensions:expr,
        $update_model:expr,
        $queries:expr,
        $implementation_module:expr,
        $strengths:expr,
        $limitations:expr,
        $cad_workloads:expr $(,)?
    ) => {
        SpatialStructureDescriptor {
            id: $id,
            family: $family,
            maturity: $maturity,
            dimensions: $dimensions,
            update_model: $update_model,
            queries: $queries,
            implementation_module: $implementation_module,
            strengths: $strengths,
            limitations: $limitations,
            cad_workloads: $cad_workloads,
        }
    };
}

mod approximate_neighborhood;
mod bounds_hierarchy;
mod dynamic_broad_phase;
mod metric_neighborhood;
mod orthogonal_range;
mod out_of_core_hierarchy;
mod parametric_domain;
mod point_location;
mod space_partition;
mod spatial_ordering;
mod spatiotemporal;
mod voxel_field;

/// 完整空间结构路线图；顺序保持原目录，规划不表示可调用实现。
pub const SPATIAL_STRUCTURE_CATALOG: &[SpatialStructureDescriptor] = &[
    bounds_hierarchy::BOUNDS_BVH,
    bounds_hierarchy::BOUNDS_SEGMENT_BVH_2D,
    bounds_hierarchy::BOUNDS_WIDE_BVH,
    bounds_hierarchy::BOUNDS_LBVH,
    bounds_hierarchy::BOUNDS_BIH,
    bounds_hierarchy::BOUNDS_OBB_TREE,
    bounds_hierarchy::BOUNDS_KDOP_TREE,
    metric_neighborhood::METRIC_KD_TREE,
    metric_neighborhood::METRIC_BALL_TREE,
    metric_neighborhood::METRIC_VP_TREE,
    metric_neighborhood::METRIC_COVER_TREE,
    metric_neighborhood::METRIC_GNAT,
    approximate_neighborhood::APPROX_HNSW,
    approximate_neighborhood::APPROX_LSH,
    approximate_neighborhood::APPROX_IVF_PQ,
    approximate_neighborhood::APPROX_RANDOMIZED_KD_FOREST,
    orthogonal_range::RANGE_PACKED_RTREE,
    orthogonal_range::RANGE_RSTAR_TREE,
    orthogonal_range::RANGE_LOOSE_QUADTREE,
    orthogonal_range::RANGE_LOOSE_OCTREE,
    orthogonal_range::RANGE_RANGE_TREE,
    orthogonal_range::RANGE_HILBERT_RTREE,
    dynamic_broad_phase::BROAD_PHASE_DYNAMIC_AABB_TREE,
    dynamic_broad_phase::BROAD_PHASE_SWEEP_AND_PRUNE,
    dynamic_broad_phase::BROAD_PHASE_UNIFORM_GRID,
    dynamic_broad_phase::BROAD_PHASE_HIERARCHICAL_GRID,
    dynamic_broad_phase::BROAD_PHASE_SPATIAL_HASH,
    space_partition::PARTITION_PLANE_BSP,
    space_partition::PARTITION_TRIANGLE_BSP,
    space_partition::PARTITION_SOLID_BSP,
    space_partition::PARTITION_CELL_PORTAL,
    point_location::LOCATION_INTERVAL_TREE,
    point_location::LOCATION_SEGMENT_TREE,
    point_location::LOCATION_TRAPEZOIDAL_MAP,
    point_location::LOCATION_KIRKPATRICK,
    point_location::LOCATION_WINDING_HIERARCHY,
    parametric_domain::PARAMETER_CURVE_INTERVAL,
    parametric_domain::PARAMETER_SURFACE_PATCH,
    parametric_domain::PARAMETER_BEZIER_CLIP_TREE,
    parametric_domain::PARAMETER_NURBS_PATCH_HIERARCHY,
    voxel_field::VOXEL_SPARSE_OCTREE,
    voxel_field::VOXEL_SVO,
    voxel_field::VOXEL_DAG,
    voxel_field::VOXEL_NARROW_BAND_SDF_BLOCKS,
    spatial_ordering::ORDERING_MORTON,
    spatial_ordering::ORDERING_HILBERT,
    spatial_ordering::ORDERING_LINEAR_OCTREE,
    spatiotemporal::TIME_SWEPT_BVH,
    spatiotemporal::TIME_TEMPORAL_INTERVAL_TREE,
    spatiotemporal::TIME_EVENT_CALENDAR,
    spatiotemporal::TIME_BVH4D,
    spatiotemporal::TIME_KINETIC_CERTIFICATES,
    out_of_core_hierarchy::OUT_OF_CORE_PAGED_BTREE,
    out_of_core_hierarchy::OUT_OF_CORE_CHUNK_HIERARCHY,
    out_of_core_hierarchy::OUT_OF_CORE_RTREE,
    out_of_core_hierarchy::OUT_OF_CORE_HLOD_DAG,
];
