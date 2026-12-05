#![doc = include_str!("../docs/overview.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

// 模块声明
pub mod capacity_flow;
pub mod diagnostics;
pub mod directed_graph;
pub mod disjoint_set;
pub mod error;
pub mod generational_arena;
pub mod graph;
pub mod reduction;
pub mod revision;
pub mod scalar;
pub mod segment_tree_schedule;
pub mod structure_catalog;
pub mod structure_contract;
pub mod structure_factory;
pub mod structure_registrations;

mod mat2;
mod mat3;
mod mat4;
mod mat4_checked_trs;
mod mat4_checked_trs_inverse;
mod mat4_simd;
mod quat;
mod quat_euler_zyx;
mod vec2;
mod vec3;
mod xy;
mod xya;
mod xyz;
mod xyza;
mod xyzw;

// 公开导出
pub use directed_graph::{DirectedGraph, DirectedGraphAnalysis};
pub use disjoint_set::{
    DisjointSet, DisjointSetError, DynamicConnectivityAnswer, DynamicConnectivityOperation,
    OfflineDynamicConnectivityError, RollbackDisjointSet, RollbackSnapshot,
    solve_offline_dynamic_connectivity,
};
pub use error::{RcmgError, Result};
pub use generational_arena::{
    GenerationalArena, GenerationalArenaError, GenerationalHandle, ScopedGenerationalArena,
    ScopedGenerationalHandle,
};
pub use revision::cache::{
    RevisionCacheAddress, RevisionCacheEntryMetadata, RevisionCacheError,
    RevisionCacheInsertReport, RevisionCacheInvalidationReport, RevisionCachePolicy,
    RevisionCachePromotionReport, RevisionCacheStatistics, RevisionDerivedCache,
};
pub use revision::{
    Revision, RevisionBranch, RevisionBranchId, RevisionDag, RevisionEdit, RevisionError,
    RevisionId, RevisionMetadata, RevisionStatistics, RevisionValidationIssue,
    RevisionValidationIssueKind, RevisionValidationReport,
};
pub use scalar::{FloatScalar, Scalar, SignedScalar};
pub use segment_tree_schedule::{
    SegmentTreeSchedule, SegmentTreeScheduleError, SegmentTreeScheduleVisitor,
};
pub use structure_contract::{
    CapabilityFirstStructurePolicy, LeafBackendMaturity, LeafStructureBackend,
    LeafStructureCatalog, StructureBackendGuarantees, StructureBackendRegistration,
    StructureCapability, StructureCompatibility, StructureCompatibilityIssue, StructureDeterminism,
    StructureDimensionality, StructureDomainId, StructureExactness, StructureMemoryModel,
    StructureRequirement, StructureScenarioAdapter, StructureSelectionPolicy, StructureUpdateModel,
    structure_domain_for_family_id, structure_domains,
};
pub use structure_factory::{
    StructureBackendFactory, StructureFactoryBuildError, StructureFactoryRegistry,
    StructureFactoryRegistryError,
};
pub use structure_registrations::{core_backend_registration, core_backend_registrations};

pub use mat2::Mat2;
pub use mat3::Mat3;
pub use mat4::Mat4;
pub use mat4_checked_trs::{ScaleRotationTranslation, TrsDecompositionError};
pub use mat4_simd::Mat4Simd;
pub use quat::Quat;
pub use vec2::Vec2;
pub use vec3::Vec3;
pub use xy::XY;
pub use xya::XYA;
pub use xyz::XYZ;
pub use xyza::XYZA;
pub use xyzw::XYZW;

#[cfg(test)]
mod tests;
