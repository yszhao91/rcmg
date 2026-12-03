//! 基于叶级目录和中立能力需求的空间后端选择器。
//!
//! 本模块返回开放式后端 ID，而不是封闭的实现枚举。默认策略只对算法家族做语义排序，
//! 同一家族内保持目录稳定顺序；生产环境可注入基准或遥测策略替换默认排序。

use rcmg_core::{
    CapabilityFirstStructurePolicy, LeafBackendMaturity, StructureCapability,
    StructureCompatibility, StructureDimensionality, StructureExactness, StructureMemoryModel,
    StructureRequirement, StructureSelectionPolicy, StructureUpdateModel, structure_domains,
};

use super::registrations::spatial_backend_registration;
use super::{
    SPATIAL_STRUCTURE_CATALOG, SpatialMutationPattern, SpatialPrimitiveKind, SpatialProfileError,
    SpatialStructureDescriptor, SpatialStructureFamily, SpatialWorkloadProfile,
};

const STATIC_QUERY_UPDATES: &[StructureUpdateModel] = &[
    StructureUpdateModel::Refit,
    StructureUpdateModel::ImmutableBuild,
    StructureUpdateModel::Versioned,
    StructureUpdateModel::Incremental,
];
const STATIC_BUILD_UPDATES: &[StructureUpdateModel] = &[
    StructureUpdateModel::ImmutableBuild,
    StructureUpdateModel::Refit,
    StructureUpdateModel::Incremental,
    StructureUpdateModel::Versioned,
];
const REFIT_UPDATES: &[StructureUpdateModel] = &[
    StructureUpdateModel::Refit,
    StructureUpdateModel::Incremental,
    StructureUpdateModel::Versioned,
];
const APPEND_UPDATES: &[StructureUpdateModel] = &[
    StructureUpdateModel::Incremental,
    StructureUpdateModel::Versioned,
    StructureUpdateModel::ImmutableBuild,
];
const DYNAMIC_UPDATES: &[StructureUpdateModel] = &[
    StructureUpdateModel::Incremental,
    StructureUpdateModel::Refit,
    StructureUpdateModel::Versioned,
];
const RESIDENT_MEMORY: &[StructureMemoryModel] = &[StructureMemoryModel::Resident];

/// 候选的可解释、可稳定比较排序键，数值越小优先级越高。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpatialCandidateRank {
    /// 算法家族与负载语义的距离。
    pub semantic_fit: u8,
    /// 后端更新模型在场景偏好中的序号。
    pub update_preference: usize,
    /// 内存模型在场景偏好中的序号。
    pub memory_preference: usize,
}

/// 可替换的目录候选排序策略。
pub trait SpatialCatalogRankingPolicy {
    /// 返回候选排序键；返回 `None` 可由部署策略禁用兼容但不期望使用的后端。
    fn rank(
        &self,
        profile: SpatialWorkloadProfile,
        descriptor: &'static SpatialStructureDescriptor,
        compatibility: StructureCompatibility,
    ) -> Option<SpatialCandidateRank>;
}

/// 默认族级排序策略，不对同一家族伪造静态性能分数。
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultSpatialCatalogRankingPolicy;

impl SpatialCatalogRankingPolicy for DefaultSpatialCatalogRankingPolicy {
    fn rank(
        &self,
        profile: SpatialWorkloadProfile,
        descriptor: &'static SpatialStructureDescriptor,
        compatibility: StructureCompatibility,
    ) -> Option<SpatialCandidateRank> {
        Some(SpatialCandidateRank {
            semantic_fit: family_fit(profile, descriptor.family),
            update_preference: compatibility.update_preference,
            memory_preference: compatibility.memory_preference,
        })
    }
}

/// 仅允许已经接入当前类型化端口工厂的后端参与排序。
pub struct AvailableSpatialCatalogRankingPolicy<'a> {
    available_backend_ids: &'a [&'static str],
    inner: &'a dyn SpatialCatalogRankingPolicy,
}

impl<'a> AvailableSpatialCatalogRankingPolicy<'a> {
    /// 包装一个排序策略并限定当前装配根实际可构建的后端 ID。
    pub const fn new(
        available_backend_ids: &'a [&'static str],
        inner: &'a dyn SpatialCatalogRankingPolicy,
    ) -> Self {
        Self {
            available_backend_ids,
            inner,
        }
    }
}

impl SpatialCatalogRankingPolicy for AvailableSpatialCatalogRankingPolicy<'_> {
    fn rank(
        &self,
        profile: SpatialWorkloadProfile,
        descriptor: &'static SpatialStructureDescriptor,
        compatibility: StructureCompatibility,
    ) -> Option<SpatialCandidateRank> {
        self.available_backend_ids
            .contains(&descriptor.id)
            .then(|| self.inner.rank(profile, descriptor, compatibility))
            .flatten()
    }
}

/// 开放式目录选择结果，可由后端工厂通过稳定 ID 实例化。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialCatalogSelection {
    /// 选中的叶级描述符。
    pub descriptor: &'static SpatialStructureDescriptor,
    /// 可解释排序键。
    pub rank: SpatialCandidateRank,
}

impl SpatialCatalogSelection {
    /// 返回跨版本稳定后端 ID。
    pub const fn backend_id(self) -> &'static str {
        self.descriptor.id
    }

    /// 返回唯一实现模块；规划后端可能为 `None`。
    pub const fn implementation_module(self) -> Option<&'static str> {
        self.descriptor.implementation_module
    }
}

/// 目录选择失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialCatalogSelectionError {
    /// 输入负载画像无效。
    InvalidProfile(SpatialProfileError),
    /// 当前目录没有满足硬能力与工程保证的已交付后端。
    NoCompatibleBackend,
}

/// 基于统一目录的开放式空间后端选择器。
#[derive(Debug, Clone, Copy, Default)]
pub struct SpatialCatalogSelector;

impl SpatialCatalogSelector {
    /// 使用默认能力过滤和族级排序策略选择后端。
    pub fn select(
        profile: SpatialWorkloadProfile,
    ) -> Result<SpatialCatalogSelection, SpatialCatalogSelectionError> {
        Self::select_with_policy(profile, &DefaultSpatialCatalogRankingPolicy)
    }

    /// 只从当前类型化端口已经装配工厂的稳定后端 ID 中选择。
    pub fn select_available(
        profile: SpatialWorkloadProfile,
        available_backend_ids: &[&'static str],
    ) -> Result<SpatialCatalogSelection, SpatialCatalogSelectionError> {
        let ranking = AvailableSpatialCatalogRankingPolicy::new(
            available_backend_ids,
            &DefaultSpatialCatalogRankingPolicy,
        );
        Self::select_with_policy(profile, &ranking)
    }

    /// 使用部署方提供的排序策略选择后端。
    pub fn select_with_policy(
        profile: SpatialWorkloadProfile,
        ranking: &dyn SpatialCatalogRankingPolicy,
    ) -> Result<SpatialCatalogSelection, SpatialCatalogSelectionError> {
        let profile = profile
            .validate()
            .map_err(SpatialCatalogSelectionError::InvalidProfile)?;
        let mut capabilities = [StructureCapability::BoundsRange; 7];
        let capability_count = collect_capabilities(profile, &mut capabilities);
        let requirement = StructureRequirement {
            semantic_id: "rcmg-spatial.workload",
            domain: profile_domain(profile),
            preferred_family: None,
            required_capabilities: &capabilities[..capability_count],
            accepted_updates: accepted_updates(profile),
            dimensionality: dimensionality(profile.dimensions),
            accepted_memory_models: RESIDENT_MEMORY,
            minimum_exactness: minimum_exactness(profile),
            minimum_maturity: LeafBackendMaturity::Available,
            deterministic: true,
            concurrent_readers: false,
            atomic_publication: false,
        };
        let compatibility_policy = CapabilityFirstStructurePolicy;
        let mut best: Option<SpatialCatalogSelection> = None;

        for descriptor in SPATIAL_STRUCTURE_CATALOG {
            let registration = spatial_backend_registration(descriptor);
            let Ok(compatibility) = compatibility_policy.evaluate(&registration, requirement)
            else {
                continue;
            };
            let Some(rank) = ranking.rank(profile, descriptor, compatibility) else {
                continue;
            };
            if best.is_none_or(|current| rank < current.rank) {
                best = Some(SpatialCatalogSelection { descriptor, rank });
            }
        }

        best.ok_or(SpatialCatalogSelectionError::NoCompatibleBackend)
    }
}

fn collect_capabilities(
    profile: SpatialWorkloadProfile,
    output: &mut [StructureCapability; 7],
) -> usize {
    let mut count = 0;
    if profile.queries.bounds_overlap > 0 || profile.queries.radius > 0 || profile.queries.range > 0
    {
        push_unique(output, &mut count, StructureCapability::BoundsRange);
    }
    if profile.queries.ray > 0 {
        push_unique(output, &mut count, StructureCapability::RayCast);
    }
    if profile.queries.candidate_pairs > 0 {
        push_unique(output, &mut count, StructureCapability::PairBroadPhase);
    }
    if profile.queries.nearest > 0 {
        push_unique(output, &mut count, StructureCapability::Nearest);
    }
    if profile.queries.plane_partition > 0 {
        push_unique(output, &mut count, StructureCapability::PointLocation);
    }
    count
}

fn push_unique(
    output: &mut [StructureCapability; 7],
    count: &mut usize,
    capability: StructureCapability,
) {
    if !output[..*count].contains(&capability) {
        output[*count] = capability;
        *count += 1;
    }
}

const fn profile_domain(profile: SpatialWorkloadProfile) -> rcmg_core::StructureDomainId {
    if matches!(profile.primitive_kind, SpatialPrimitiveKind::Point) && profile.queries.nearest > 0
    {
        structure_domains::METRIC
    } else {
        structure_domains::SPATIAL
    }
}

const fn minimum_exactness(profile: SpatialWorkloadProfile) -> StructureExactness {
    if matches!(profile.primitive_kind, SpatialPrimitiveKind::Point) && profile.queries.nearest > 0
    {
        StructureExactness::Exact
    } else {
        StructureExactness::Conservative
    }
}

const fn accepted_updates(profile: SpatialWorkloadProfile) -> &'static [StructureUpdateModel] {
    match profile.mutation {
        SpatialMutationPattern::Static
            if matches!(
                profile.optimization,
                super::SpatialOptimizationPriority::BuildSpeed
            ) =>
        {
            STATIC_BUILD_UPDATES
        }
        SpatialMutationPattern::Static => STATIC_QUERY_UPDATES,
        SpatialMutationPattern::TransformOnly => REFIT_UPDATES,
        SpatialMutationPattern::AppendOnly => APPEND_UPDATES,
        SpatialMutationPattern::SparseDynamic | SpatialMutationPattern::HighlyDynamic => {
            DYNAMIC_UPDATES
        }
    }
}

const fn dimensionality(dimensions: usize) -> Option<StructureDimensionality> {
    match dimensions {
        1 => Some(StructureDimensionality::One),
        2 => Some(StructureDimensionality::Two),
        3 => Some(StructureDimensionality::Three),
        _ => Some(StructureDimensionality::Arbitrary),
    }
}

const fn family_fit(profile: SpatialWorkloadProfile, family: SpatialStructureFamily) -> u8 {
    if matches!(profile.primitive_kind, SpatialPrimitiveKind::PlanePartition) {
        return if matches!(family, SpatialStructureFamily::SpacePartition) {
            0
        } else {
            3
        };
    }
    if matches!(profile.primitive_kind, SpatialPrimitiveKind::Point) {
        return if matches!(family, SpatialStructureFamily::MetricNeighborhood) {
            0
        } else {
            3
        };
    }
    if matches!(profile.mutation, SpatialMutationPattern::Static) && profile.queries.range > 0 {
        return match family {
            SpatialStructureFamily::OrthogonalRange => 0,
            SpatialStructureFamily::BoundsHierarchy => 1,
            _ => 3,
        };
    }
    if matches!(
        profile.mutation,
        SpatialMutationPattern::SparseDynamic | SpatialMutationPattern::HighlyDynamic
    ) {
        return match family {
            SpatialStructureFamily::DynamicBroadPhase => 0,
            SpatialStructureFamily::BoundsHierarchy | SpatialStructureFamily::OrthogonalRange => 1,
            _ => 3,
        };
    }
    match family {
        SpatialStructureFamily::BoundsHierarchy => 0,
        SpatialStructureFamily::OrthogonalRange => 1,
        _ => 3,
    }
}
