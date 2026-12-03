use core::fmt;

use rcmg_core::{FloatScalar, XYZ};

use crate::policy::SpatialCatalogSelectionError;
use crate::{
    PlaneBspBuildError, PlaneBspBuildReport, PlaneBspOptions, PlaneBspTree,
    PlanePartitionPrimitive, PlaneRelation, SpatialChangeSet, SpatialIndexHealth, SpatialIndexKind,
    SpatialIndexPlan, SpatialIndexSelector, SpatialLifecyclePolicy, SpatialMaintenanceDecision,
    SpatialPrimitiveKind, SpatialProfileError, SpatialWorkloadProfile,
};

const PARTITION_BACKEND_IDS: &[&str] = &["partition.plane_bsp"];

/// 自适应空间分割门面错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptivePartitionError {
    /// 负载画像无效。
    Profile(SpatialProfileError),
    /// 统一目录没有找到兼容且已装配的空间分割后端。
    CatalogSelection(SpatialCatalogSelectionError),
    /// 负载画像不是平面分割 primitive。
    IncompatiblePrimitiveKind(SpatialPrimitiveKind),
    /// 当前分割语义不支持选择出的后端。
    UnsupportedIndex(SpatialIndexKind),
    /// 目录选择结果尚未接入旧运行时载体。
    UnsupportedBackend(&'static str),
    /// BSP 构建失败。
    Build(PlaneBspBuildError),
}

impl fmt::Display for AdaptivePartitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(error) => write!(formatter, "空间负载画像无效: {error}"),
            Self::CatalogSelection(error) => write!(formatter, "空间分割目录选择失败: {error:?}"),
            Self::IncompatiblePrimitiveKind(kind) => {
                write!(formatter, "空间分割门面不接受 {kind:?} primitive")
            }
            Self::UnsupportedIndex(kind) => write!(formatter, "空间分割门面不支持 {kind:?} 后端"),
            Self::UnsupportedBackend(id) => write!(formatter, "空间分割门面未装配 {id} 后端"),
            Self::Build(error) => write!(formatter, "空间分割构建失败: {error}"),
        }
    }
}

impl From<SpatialProfileError> for AdaptivePartitionError {
    fn from(value: SpatialProfileError) -> Self {
        Self::Profile(value)
    }
}

impl From<SpatialCatalogSelectionError> for AdaptivePartitionError {
    fn from(value: SpatialCatalogSelectionError) -> Self {
        Self::CatalogSelection(value)
    }
}

impl From<PlaneBspBuildError> for AdaptivePartitionError {
    fn from(value: PlaneBspBuildError) -> Self {
        Self::Build(value)
    }
}

/// 平面分类与切分负载的统一门面。
#[derive(Debug, Clone)]
pub struct AdaptivePartitionIndex<P, T: FloatScalar> {
    tree: PlaneBspTree<P, T>,
    plan: SpatialIndexPlan,
}

impl<P: PlanePartitionPrimitive<T>, T: FloatScalar> AdaptivePartitionIndex<P, T> {
    /// 根据平面分割画像构建后端。
    pub fn build(
        profile: SpatialWorkloadProfile,
        primitives: alloc::vec::Vec<P>,
        options: PlaneBspOptions<T>,
    ) -> Result<Self, AdaptivePartitionError> {
        if profile.primitive_kind != SpatialPrimitiveKind::PlanePartition {
            return Err(AdaptivePartitionError::IncompatiblePrimitiveKind(
                profile.primitive_kind,
            ));
        }
        let selection =
            SpatialIndexSelector::select_catalog_available(profile, PARTITION_BACKEND_IDS)?;
        let plan = SpatialIndexPlan::from_catalog_selection(selection, profile.optimization)
            .ok_or(AdaptivePartitionError::UnsupportedBackend(
                selection.backend_id(),
            ))?;
        if plan.kind != SpatialIndexKind::PlaneBsp {
            return Err(AdaptivePartitionError::UnsupportedIndex(plan.kind));
        }
        Ok(Self {
            tree: PlaneBspTree::try_build(primitives, options)?,
            plan,
        })
    }

    /// 当前实际采用的后端与维护计划。
    pub const fn plan(&self) -> SpatialIndexPlan {
        self.plan
    }

    /// 对点执行层次分类。
    pub fn classify_point(&self, point: XYZ<T>) -> Result<PlaneRelation, PlaneBspBuildError> {
        self.tree.classify_point(point)
    }

    /// 对 primitive 执行层次分类。
    pub fn classify_primitive(&self, primitive: &P) -> Result<PlaneRelation, PlaneBspBuildError> {
        self.tree.classify_primitive(primitive)
    }

    /// 返回构建资源与切分统计。
    pub fn report(&self) -> PlaneBspBuildReport {
        self.tree.report()
    }

    /// 返回底层 BSP 的只读视图，供需要遍历切分片段的算法使用。
    pub fn tree(&self) -> &PlaneBspTree<P, T> {
        &self.tree
    }

    /// 使用统一生命周期策略生成维护决策。
    pub fn maintenance_decision(
        &self,
        policy: SpatialLifecyclePolicy,
        changes: SpatialChangeSet,
        health: SpatialIndexHealth,
    ) -> SpatialMaintenanceDecision {
        policy.decide(self.plan, changes, health)
    }
}
