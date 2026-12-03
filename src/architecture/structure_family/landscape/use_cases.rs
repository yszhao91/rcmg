use super::model::{
    ResidencyModel as R, StructureCapability as C, StructureUseCase, UpdateModel as U,
};

/// 专业场景只表达能力与运行约束，由选择策略组合一个或多个结构家族。
pub static PROFESSIONAL_USE_CASES: &[StructureUseCase] = &[
    StructureUseCase {
        key: "cad-interactive-selection",
        required: &[C::RayCast, C::Nearest, C::PointLocation],
        optional: &[C::AttributeFiltering, C::GpuTraversal],
        accepted_updates: &[U::Refit, U::Incremental, U::FullyDynamic],
        accepted_residencies: &[R::CpuMemory, R::GpuMemory],
    },
    StructureUseCase {
        key: "cad-sketch-region",
        required: &[
            C::FaceEdgeVertexIncidence,
            C::BoundaryTraversal,
            C::PointLocation,
        ],
        optional: &[C::Snapshot, C::TransactionalUpdate],
        accepted_updates: &[U::Incremental, U::FullyDynamic, U::PersistentCopyOnWrite],
        accepted_residencies: &[R::CpuMemory],
    },
    StructureUseCase {
        key: "brep-modeling",
        required: &[
            C::FaceEdgeVertexIncidence,
            C::EulerEditing,
            C::DependencyTraversal,
        ],
        optional: &[C::NonManifoldIncidence, C::Snapshot, C::TransactionalUpdate],
        accepted_updates: &[U::Incremental, U::PersistentCopyOnWrite],
        accepted_residencies: &[R::CpuMemory],
    },
    StructureUseCase {
        key: "mesh-editing",
        required: &[
            C::FaceEdgeVertexIncidence,
            C::BoundaryTraversal,
            C::EulerEditing,
        ],
        optional: &[C::NonManifoldIncidence, C::ConnectedComponents],
        accepted_updates: &[U::Incremental, U::FullyDynamic],
        accepted_residencies: &[R::CpuMemory, R::CacheAwareCpu],
    },
    StructureUseCase {
        key: "collision-broad-phase",
        required: &[C::OverlapQuery, C::OverlapPairGeneration],
        optional: &[C::TemporalCoherence, C::GpuBuild, C::GpuTraversal],
        accepted_updates: &[U::Refit, U::Incremental, U::FullyDynamic],
        accepted_residencies: &[R::CpuMemory, R::GpuMemory],
    },
    StructureUseCase {
        key: "continuous-collision-detection",
        required: &[C::ContinuousCollisionCandidates, C::TemporalCoherence],
        optional: &[C::OverlapPairGeneration, C::GpuTraversal],
        accepted_updates: &[U::Refit, U::Incremental, U::Streaming],
        accepted_residencies: &[R::CpuMemory, R::GpuMemory],
    },
    StructureUseCase {
        key: "point-cloud-processing",
        required: &[C::KNearest, C::RadiusQuery],
        optional: &[
            C::ApproximateMetricQuery,
            C::HighDimensionalQuery,
            C::OutOfCorePaging,
        ],
        accepted_updates: &[U::ImmutableBuild, U::Incremental, U::Streaming],
        accepted_residencies: &[R::CpuMemory, R::GpuMemory, R::OutOfCore],
    },
    StructureUseCase {
        key: "assembly-constraint-solving",
        required: &[
            C::ConstraintPropagation,
            C::SparseAssembly,
            C::SparseFactorization,
        ],
        optional: &[
            C::IncrementalLinearization,
            C::ConnectedComponents,
            C::Snapshot,
        ],
        accepted_updates: &[U::Incremental, U::FullyDynamic],
        accepted_residencies: &[R::CpuMemory, R::CacheAwareCpu],
    },
    StructureUseCase {
        key: "parametric-history-and-topology-naming",
        required: &[C::DependencyTraversal, C::Snapshot, C::TransactionalUpdate],
        optional: &[C::AttributeFiltering, C::CompressedStorage],
        accepted_updates: &[U::Incremental, U::PersistentCopyOnWrite],
        accepted_residencies: &[R::CpuMemory, R::OutOfCore],
    },
    StructureUseCase {
        key: "voxel-and-implicit-modeling",
        required: &[C::VoxelAccess, C::SignedDistance],
        optional: &[
            C::IsoSurfaceExtraction,
            C::BooleanHierarchy,
            C::GpuTraversal,
        ],
        accepted_updates: &[U::ImmutableBuild, U::Incremental, U::Streaming],
        accepted_residencies: &[R::CpuMemory, R::GpuMemory, R::OutOfCore],
    },
    StructureUseCase {
        key: "massive-model-streaming",
        required: &[C::OutOfCorePaging, C::CompressedStorage],
        optional: &[C::FrustumQuery, C::AttributeFiltering, C::Snapshot],
        accepted_updates: &[U::ImmutableBuild, U::Streaming, U::PersistentCopyOnWrite],
        accepted_residencies: &[R::OutOfCore, R::Distributed, R::GpuMemory],
    },
    StructureUseCase {
        key: "mechanism-simulation",
        required: &[
            C::DependencyTraversal,
            C::ConstraintPropagation,
            C::TemporalCoherence,
        ],
        optional: &[
            C::ContinuousCollisionCandidates,
            C::IncrementalLinearization,
        ],
        accepted_updates: &[U::Incremental, U::FullyDynamic, U::Streaming],
        accepted_residencies: &[R::CpuMemory, R::GpuMemory],
    },
];

pub fn professional_use_case(key: &str) -> Option<&'static StructureUseCase> {
    PROFESSIONAL_USE_CASES
        .iter()
        .find(|profile| profile.key == key)
}
