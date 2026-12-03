//! `rcmg-spatial` 叶级目录到跨领域结构契约的登记适配。

use rcmg_core::{
    CapabilityFirstStructurePolicy, StructureBackendGuarantees, StructureBackendRegistration,
    StructureCompatibility, StructureDeterminism, StructureDomainId, StructureExactness,
    StructureMemoryModel, StructureRequirement, StructureSelectionPolicy, structure_domains,
};

use super::{
    SPATIAL_STRUCTURE_CATALOG, SpatialStructureDescriptor, SpatialStructureFamily,
    SpatialStructureUpdateModel,
};

const RESIDENT: &[StructureMemoryModel] = &[StructureMemoryModel::Resident];
const RESIDENT_CHUNKED: &[StructureMemoryModel] = &[
    StructureMemoryModel::Resident,
    StructureMemoryModel::Chunked,
];
const STREAMING: &[StructureMemoryModel] = &[
    StructureMemoryModel::OutOfCore,
    StructureMemoryModel::Chunked,
];

/// 一个通过统一硬兼容策略的空间目录候选。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialBackendCandidate {
    /// 叶级空间结构描述符。
    pub descriptor: &'static SpatialStructureDescriptor,
    /// 供基准和遥测策略继续排序的兼容事实。
    pub compatibility: StructureCompatibility,
}

/// 将空间叶级描述符投影为跨领域后端登记。
///
/// 当前目录没有逐实现的并发字段，因此采用保守规则：只有不可变或版本化结构声明
/// 并发快照读取和原子发布；可变结构必须由上层快照容器提供这两项保证。
pub fn spatial_backend_registration(
    descriptor: &'static SpatialStructureDescriptor,
) -> StructureBackendRegistration<'static> {
    StructureBackendRegistration {
        catalog: super::SPATIAL_LEAF_STRUCTURE_CATALOG,
        domain: domain_for(descriptor.family),
        backend: descriptor,
        memory_models: memory_models_for(descriptor.family),
        guarantees: StructureBackendGuarantees {
            exactness: exactness_for(descriptor.family),
            determinism: StructureDeterminism::Stable,
            concurrent_readers: immutable_or_versioned(descriptor.update_model),
            atomic_publication: immutable_or_versioned(descriptor.update_model),
        },
    }
}

/// 以稳定目录顺序枚举全部空间后端登记，包括规划中的后端。
pub fn spatial_backend_registrations() -> impl Iterator<Item = StructureBackendRegistration<'static>>
{
    SPATIAL_STRUCTURE_CATALOG
        .iter()
        .map(spatial_backend_registration)
}

/// 使用调用方策略发现兼容候选，不在此处硬编码业务场景或性能结论。
pub fn spatial_backend_candidates<'a>(
    requirement: StructureRequirement<'a>,
    policy: &'a dyn StructureSelectionPolicy,
) -> impl Iterator<Item = SpatialBackendCandidate> + 'a {
    SPATIAL_STRUCTURE_CATALOG
        .iter()
        .filter_map(move |descriptor| {
            let registration = spatial_backend_registration(descriptor);
            policy
                .evaluate(&registration, requirement)
                .ok()
                .map(|compatibility| SpatialBackendCandidate {
                    descriptor,
                    compatibility,
                })
        })
}

/// 使用 RCMG 默认能力优先策略发现兼容候选。
pub fn default_spatial_backend_candidates(
    requirement: StructureRequirement<'_>,
) -> impl Iterator<Item = SpatialBackendCandidate> + '_ {
    spatial_backend_candidates(requirement, &CapabilityFirstStructurePolicy)
}

const fn domain_for(family: SpatialStructureFamily) -> StructureDomainId {
    match family {
        SpatialStructureFamily::MetricNeighborhood
        | SpatialStructureFamily::ApproximateNeighborhood => structure_domains::METRIC,
        SpatialStructureFamily::ParametricDomain => structure_domains::PARAMETRIC,
        SpatialStructureFamily::VoxelField => structure_domains::FIELD,
        SpatialStructureFamily::Spatiotemporal => structure_domains::TEMPORAL,
        SpatialStructureFamily::BoundsHierarchy
        | SpatialStructureFamily::OrthogonalRange
        | SpatialStructureFamily::DynamicBroadPhase
        | SpatialStructureFamily::SpacePartition
        | SpatialStructureFamily::PointLocation
        | SpatialStructureFamily::SpatialOrdering
        | SpatialStructureFamily::OutOfCoreHierarchy => structure_domains::SPATIAL,
    }
}

const fn memory_models_for(family: SpatialStructureFamily) -> &'static [StructureMemoryModel] {
    match family {
        SpatialStructureFamily::OutOfCoreHierarchy => STREAMING,
        SpatialStructureFamily::VoxelField => RESIDENT_CHUNKED,
        _ => RESIDENT,
    }
}

const fn exactness_for(family: SpatialStructureFamily) -> StructureExactness {
    match family {
        SpatialStructureFamily::MetricNeighborhood
        | SpatialStructureFamily::ParametricDomain
        | SpatialStructureFamily::SpatialOrdering => StructureExactness::Exact,
        SpatialStructureFamily::ApproximateNeighborhood | SpatialStructureFamily::VoxelField => {
            StructureExactness::Approximate
        }
        SpatialStructureFamily::BoundsHierarchy
        | SpatialStructureFamily::OrthogonalRange
        | SpatialStructureFamily::DynamicBroadPhase
        | SpatialStructureFamily::SpacePartition
        | SpatialStructureFamily::PointLocation
        | SpatialStructureFamily::Spatiotemporal
        | SpatialStructureFamily::OutOfCoreHierarchy => StructureExactness::Conservative,
    }
}

const fn immutable_or_versioned(update: SpatialStructureUpdateModel) -> bool {
    matches!(
        update,
        SpatialStructureUpdateModel::ImmutableBuild | SpatialStructureUpdateModel::Versioned
    )
}
