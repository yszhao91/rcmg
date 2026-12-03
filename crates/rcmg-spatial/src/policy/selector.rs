use super::{
    SpatialDistribution, SpatialMutationPattern, SpatialOptimizationPriority, SpatialPrimitiveKind,
    SpatialProfileError, SpatialQueryKind, SpatialWorkloadProfile,
};
use crate::{BvhBuildOptions, BvhBuildStrategy};

/// RCMG 拥有的空间索引实现种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialIndexKind {
    Bvh,
    DynamicAabbTree,
    PackedRTree,
    RStarTree,
    KdTree,
    Octree,
    UniformGrid,
    PlaneBsp,
}

impl SpatialIndexKind {
    /// 返回机器可读空间结构目录中的稳定 ID。
    pub const fn catalog_id(self) -> &'static str {
        match self {
            Self::Bvh => "bounds.bvh",
            Self::DynamicAabbTree => "broad_phase.dynamic_aabb_tree",
            Self::PackedRTree => "range.packed_rtree",
            Self::RStarTree => "range.rstar_tree",
            Self::KdTree => "metric.kd_tree",
            Self::Octree => "range.loose_octree",
            Self::UniformGrid => "broad_phase.uniform_grid",
            Self::PlaneBsp => "partition.plane_bsp",
        }
    }

    /// 将已接入旧运行时载体的稳定目录 ID 转换为兼容枚举。
    pub fn from_catalog_id(id: &str) -> Option<Self> {
        match id {
            "bounds.bvh" => Some(Self::Bvh),
            "broad_phase.dynamic_aabb_tree" => Some(Self::DynamicAabbTree),
            "range.packed_rtree" => Some(Self::PackedRTree),
            "range.rstar_tree" => Some(Self::RStarTree),
            "metric.kd_tree" => Some(Self::KdTree),
            "range.loose_octree" => Some(Self::Octree),
            "broad_phase.uniform_grid" => Some(Self::UniformGrid),
            "partition.plane_bsp" => Some(Self::PlaneBsp),
            _ => None,
        }
    }
}

/// 索引在数据变化后的维护方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialUpdateStrategy {
    Immutable,
    RefitThenRebuild,
    AppendThenRebalance,
    Incremental,
    RebuildOnChange,
}

/// 可记录、可诊断的主要选择原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialSelectionReason {
    /// 由统一能力目录和端口工厂可用集合共同选择。
    CatalogCapabilityPolicy,
    /// 由装配根中的外部 Provider 和策略生成。
    ExternalProvider,
    PlanePartitionWorkload,
    StaticBoundsQueries,
    TransformOnlyBounds,
    PointNearestQueries,
    /// 点集的最近邻、半径或范围查询。
    PointQueries,
    UniformDynamicNeighborhood,
    DynamicBoundsWorkload,
    StaticRangeWorkload,
    DynamicRangeWorkload,
    SparseBoundedWorld,
    GeneralBoundsWorkload,
}

/// 空间索引选择结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialIndexPlan {
    pub kind: SpatialIndexKind,
    pub update: SpatialUpdateStrategy,
    pub bvh_options: Option<BvhBuildOptions>,
    pub reason: SpatialSelectionReason,
}

/// 不依赖封闭实现枚举的运行期空间计划。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialRuntimePlan {
    /// 跨版本稳定后端 ID。
    pub backend_id: &'static str,
    /// 数据变化后的维护策略。
    pub update: SpatialUpdateStrategy,
    /// 可选 BVH 构建参数，仅供兼容内建后端使用。
    pub bvh_options: Option<BvhBuildOptions>,
    /// 可诊断选择来源。
    pub reason: SpatialSelectionReason,
}

impl SpatialRuntimePlan {
    /// 从目录选择结果生成开放运行计划。
    pub fn from_catalog_selection(
        selection: super::catalog_selector::SpatialCatalogSelection,
        optimization: SpatialOptimizationPriority,
    ) -> Self {
        let update = match selection.descriptor.update_model {
            super::SpatialStructureUpdateModel::ImmutableBuild => SpatialUpdateStrategy::Immutable,
            super::SpatialStructureUpdateModel::Refit => SpatialUpdateStrategy::RefitThenRebuild,
            super::SpatialStructureUpdateModel::Incremental => SpatialUpdateStrategy::Incremental,
            super::SpatialStructureUpdateModel::Kinetic => SpatialUpdateStrategy::Incremental,
            super::SpatialStructureUpdateModel::Versioned => SpatialUpdateStrategy::RebuildOnChange,
        };
        Self {
            backend_id: selection.backend_id(),
            update,
            bvh_options: (selection.backend_id() == "bounds.bvh")
                .then(|| bvh_options(optimization)),
            reason: SpatialSelectionReason::CatalogCapabilityPolicy,
        }
    }

    /// 创建由外部 Provider 生成的运行计划。
    pub fn external(backend_id: &'static str, update: SpatialUpdateStrategy) -> Option<Self> {
        (!backend_id.is_empty()).then_some(Self {
            backend_id,
            update,
            bvh_options: None,
            reason: SpatialSelectionReason::ExternalProvider,
        })
    }

    /// 尝试投影为旧运行时载体计划。
    pub fn legacy_plan(self) -> Option<SpatialIndexPlan> {
        let kind = SpatialIndexKind::from_catalog_id(self.backend_id)?;
        Some(SpatialIndexPlan {
            kind,
            update: self.update,
            bvh_options: self.bvh_options,
            reason: self.reason,
        })
    }
}

impl From<SpatialIndexPlan> for SpatialRuntimePlan {
    fn from(plan: SpatialIndexPlan) -> Self {
        Self {
            backend_id: plan.kind.catalog_id(),
            update: plan.update,
            bvh_options: plan.bvh_options,
            reason: plan.reason,
        }
    }
}

impl SpatialIndexPlan {
    const fn new(
        kind: SpatialIndexKind,
        update: SpatialUpdateStrategy,
        reason: SpatialSelectionReason,
    ) -> Self {
        Self {
            kind,
            update,
            bvh_options: None,
            reason,
        }
    }

    const fn bvh(
        update: SpatialUpdateStrategy,
        reason: SpatialSelectionReason,
        options: BvhBuildOptions,
    ) -> Self {
        Self {
            kind: SpatialIndexKind::Bvh,
            update,
            bvh_options: Some(options),
            reason,
        }
    }

    /// 将开放目录选择转换为旧运行时载体计划。
    pub fn from_catalog_selection(
        selection: super::catalog_selector::SpatialCatalogSelection,
        optimization: SpatialOptimizationPriority,
    ) -> Option<Self> {
        SpatialRuntimePlan::from_catalog_selection(selection, optimization).legacy_plan()
    }
}

/// 根据通用负载画像确定索引实现和维护策略。
#[derive(Debug, Clone, Copy, Default)]
pub struct SpatialIndexSelector;

impl SpatialIndexSelector {
    /// 使用开放式叶级目录返回后端选择，不再要求调用方匹配封闭实现枚举。
    pub fn select_catalog(
        profile: SpatialWorkloadProfile,
    ) -> Result<
        super::catalog_selector::SpatialCatalogSelection,
        super::catalog_selector::SpatialCatalogSelectionError,
    > {
        super::catalog_selector::SpatialCatalogSelector::select(profile)
    }

    /// 只从当前类型化端口已装配的后端中执行目录选择。
    pub fn select_catalog_available(
        profile: SpatialWorkloadProfile,
        available_backend_ids: &[&'static str],
    ) -> Result<
        super::catalog_selector::SpatialCatalogSelection,
        super::catalog_selector::SpatialCatalogSelectionError,
    > {
        super::catalog_selector::SpatialCatalogSelector::select_available(
            profile,
            available_backend_ids,
        )
    }

    pub fn select(
        profile: SpatialWorkloadProfile,
    ) -> Result<SpatialIndexPlan, SpatialProfileError> {
        let profile = profile.validate()?;
        let dominant = profile
            .queries
            .dominant()
            .expect("通过校验的查询组合必须存在主查询");

        if profile.primitive_kind == SpatialPrimitiveKind::PlanePartition
            || dominant == SpatialQueryKind::PlanePartition
        {
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::PlaneBsp,
                SpatialUpdateStrategy::RebuildOnChange,
                SpatialSelectionReason::PlanePartitionWorkload,
            ));
        }

        if profile.primitive_kind == SpatialPrimitiveKind::Point
            && profile.mutation == SpatialMutationPattern::HighlyDynamic
            && profile.distribution == SpatialDistribution::Uniform
            && profile.queries.nearest == 0
            && profile.queries.range == 0
            && profile.queries.neighborhood_weight() > 0
        {
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::UniformGrid,
                SpatialUpdateStrategy::Incremental,
                SpatialSelectionReason::UniformDynamicNeighborhood,
            ));
        }

        if profile.primitive_kind == SpatialPrimitiveKind::Point {
            let update = match profile.mutation {
                SpatialMutationPattern::Static => SpatialUpdateStrategy::Immutable,
                SpatialMutationPattern::AppendOnly => SpatialUpdateStrategy::AppendThenRebalance,
                _ => SpatialUpdateStrategy::RebuildOnChange,
            };
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::KdTree,
                update,
                SpatialSelectionReason::PointQueries,
            ));
        }

        if profile.mutation == SpatialMutationPattern::Static && dominant == SpatialQueryKind::Range
        {
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::PackedRTree,
                SpatialUpdateStrategy::Immutable,
                SpatialSelectionReason::StaticRangeWorkload,
            ));
        }

        if matches!(
            profile.mutation,
            SpatialMutationPattern::SparseDynamic | SpatialMutationPattern::HighlyDynamic
        ) && dominant == SpatialQueryKind::Range
        {
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::RStarTree,
                SpatialUpdateStrategy::Incremental,
                SpatialSelectionReason::DynamicRangeWorkload,
            ));
        }

        if profile.mutation == SpatialMutationPattern::HighlyDynamic
            && profile.distribution == SpatialDistribution::Uniform
            && profile.queries.neighborhood_weight() > 0
        {
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::UniformGrid,
                SpatialUpdateStrategy::Incremental,
                SpatialSelectionReason::UniformDynamicNeighborhood,
            ));
        }

        if profile.mutation == SpatialMutationPattern::SparseDynamic
            && profile.bounded_world
            && profile.distribution == SpatialDistribution::Sparse
        {
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::Octree,
                SpatialUpdateStrategy::Incremental,
                SpatialSelectionReason::SparseBoundedWorld,
            ));
        }

        if matches!(
            profile.mutation,
            SpatialMutationPattern::SparseDynamic | SpatialMutationPattern::HighlyDynamic
        ) {
            return Ok(SpatialIndexPlan::new(
                SpatialIndexKind::DynamicAabbTree,
                SpatialUpdateStrategy::Incremental,
                SpatialSelectionReason::DynamicBoundsWorkload,
            ));
        }

        let update = match profile.mutation {
            SpatialMutationPattern::Static => SpatialUpdateStrategy::Immutable,
            SpatialMutationPattern::TransformOnly => SpatialUpdateStrategy::RefitThenRebuild,
            _ => SpatialUpdateStrategy::RebuildOnChange,
        };
        let reason = match profile.mutation {
            SpatialMutationPattern::Static => SpatialSelectionReason::StaticBoundsQueries,
            SpatialMutationPattern::TransformOnly => SpatialSelectionReason::TransformOnlyBounds,
            _ => SpatialSelectionReason::GeneralBoundsWorkload,
        };
        Ok(SpatialIndexPlan::bvh(
            update,
            reason,
            bvh_options(profile.optimization),
        ))
    }
}

const fn bvh_options(priority: SpatialOptimizationPriority) -> BvhBuildOptions {
    match priority {
        SpatialOptimizationPriority::BuildSpeed => BvhBuildOptions {
            max_leaf_size: 8,
            strategy: BvhBuildStrategy::Median,
        },
        SpatialOptimizationPriority::Balanced => BvhBuildOptions {
            max_leaf_size: 4,
            strategy: BvhBuildStrategy::SurfaceAreaHeuristic,
        },
        SpatialOptimizationPriority::QueryQuality => BvhBuildOptions {
            max_leaf_size: 2,
            strategy: BvhBuildStrategy::SurfaceAreaHeuristic,
        },
    }
}
