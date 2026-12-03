//! 空间索引负载描述、算法选择和生命周期策略。
//!
//! 本模块只描述通用空间负载，不包含 CAD、物理或渲染领域语义。

mod cache;
mod catalog;
mod catalog_entries;
mod lifecycle;
mod metric_selector;
mod profile;
mod selector;

pub use cache::{
    SpatialCacheAction, SpatialCacheDecision, SpatialCacheReason, SpatialIndexStamp,
    SpatialSourceRevision,
};
pub use catalog::{
    SPATIAL_LEAF_STRUCTURE_CATALOG, SPATIAL_STRUCTURE_CATALOG, SpatialDimensionality,
    SpatialQueryCapability, SpatialStructureDescriptor, SpatialStructureFamily,
    SpatialStructureMaturity, SpatialStructureRequirements, SpatialStructureUpdateModel,
    spatial_structure_descriptor, spatial_structures,
};
pub use lifecycle::{
    SpatialChangeSet, SpatialIndexHealth, SpatialLifecyclePolicy, SpatialMaintenanceAction,
    SpatialMaintenanceDecision, SpatialMaintenanceReason,
};
pub use metric_selector::{
    MetricIndexKind, MetricIndexPlan, MetricIndexSelector, MetricMutationPattern, MetricQueryMix,
    MetricSelectionError, MetricSelectionPolicy, MetricSelectionReason, MetricSpaceKind,
    MetricWorkloadProfile,
};
pub use profile::{
    SpatialDistribution, SpatialMutationPattern, SpatialOptimizationPriority, SpatialPrimitiveKind,
    SpatialProfileError, SpatialQueryKind, SpatialQueryMix, SpatialWorkloadProfile,
};
pub use selector::{
    SpatialIndexKind, SpatialIndexPlan, SpatialIndexSelector, SpatialRuntimePlan,
    SpatialSelectionReason, SpatialUpdateStrategy,
};
pub mod catalog_selector;
pub mod registrations;
pub use catalog_selector::{
    AvailableSpatialCatalogRankingPolicy, DefaultSpatialCatalogRankingPolicy, SpatialCandidateRank,
    SpatialCatalogRankingPolicy, SpatialCatalogSelection, SpatialCatalogSelectionError,
    SpatialCatalogSelector,
};
pub use registrations::{
    SpatialBackendCandidate, default_spatial_backend_candidates, spatial_backend_candidates,
    spatial_backend_registration, spatial_backend_registrations,
};
