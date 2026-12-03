//! 根据通用负载画像选择后端的类型化包围盒索引。
//!
//! 领域对象由调用方持有，本门面只保存稳定 ID、AABB、选择计划和索引后端。

mod factory;
mod mutation;
mod partition;
mod point;
mod query;
mod runtime;
mod types;

use alloc::{boxed::Box, collections::BTreeMap};

use crate::{
    AABB, SpatialChangeSet, SpatialIndexHealth, SpatialIndexPlan, SpatialIndexSelector,
    SpatialLifecyclePolicy, SpatialMaintenanceDecision, SpatialPrimitiveKind,
    SpatialWorkloadProfile,
};

pub use factory::AdaptiveBoundsFactoryInput;
pub use partition::{AdaptivePartitionError, AdaptivePartitionIndex};
pub use point::{
    AdaptivePointBackendPort, AdaptivePointError, AdaptivePointFactoryInput, AdaptivePointIndex,
    AdaptivePointOptions, PointBackendMutation, PointEntryRef, PointQueryHit,
};
pub use runtime::{AdaptiveBoundsBackendPort, BoundsBackendMutation};
pub use types::{AdaptiveBoundsError, AdaptiveBoundsOptions};

/// 对静态 BVH、动态 AABB Tree、Octree 和 Uniform Grid 提供一致稳定 ID 接口。
#[derive(Debug, Clone)]
pub struct AdaptiveBoundsIndex<I> {
    pub(crate) backend: Box<dyn AdaptiveBoundsBackendPort<I>>,
    pub(crate) entries: BTreeMap<I, AABB>,
    plan: crate::SpatialRuntimePlan,
    options: AdaptiveBoundsOptions,
}

impl<I: Ord + Clone + 'static> AdaptiveBoundsIndex<I> {
    /// 仅执行负载校验和后端选择，不收集条目或构建索引。
    ///
    /// 派生几何等昂贵生产者可先调用该方法，以便在装配错误时快速失败。
    pub fn select_plan(
        profile: SpatialWorkloadProfile,
    ) -> Result<crate::SpatialRuntimePlan, AdaptiveBoundsError> {
        if profile.primitive_kind != SpatialPrimitiveKind::Bounds {
            return Err(AdaptiveBoundsError::IncompatiblePrimitiveKind(
                profile.primitive_kind,
            ));
        }
        let selection = SpatialIndexSelector::select_catalog_available(
            profile,
            factory::BUILT_IN_BOUNDS_BACKEND_IDS,
        )?;
        Ok(crate::SpatialRuntimePlan::from_catalog_selection(
            selection,
            profile.optimization,
        ))
    }

    /// 根据负载画像选择并构建后端。
    pub fn build(
        profile: SpatialWorkloadProfile,
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: AdaptiveBoundsOptions,
    ) -> Result<Self, AdaptiveBoundsError> {
        let plan = Self::select_plan(profile)?;
        let entries = collect_entries(entries)?;
        let backend = build_backend(plan, &entries, options)?;
        Ok(Self {
            backend,
            entries,
            plan,
            options,
        })
    }

    /// 使用调用方提供的类型化工厂构建开放式后端。
    ///
    /// 计划、工厂、运行后端和结构描述符必须使用同一个稳定 ID。后续重建由
    /// 后端端口自身负责，因此 adaptive 门面不需要知道第三方结构的具体类型。
    pub fn build_with_factory<F>(
        profile: SpatialWorkloadProfile,
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: AdaptiveBoundsOptions,
        plan: crate::SpatialRuntimePlan,
        factory: &F,
    ) -> Result<Self, AdaptiveBoundsError>
    where
        F: rcmg_core::StructureBackendFactory<
                Input = AdaptiveBoundsFactoryInput<I>,
                Output = Box<dyn AdaptiveBoundsBackendPort<I>>,
                Error = AdaptiveBoundsError,
            > + ?Sized,
    {
        if profile.primitive_kind != SpatialPrimitiveKind::Bounds {
            return Err(AdaptiveBoundsError::IncompatiblePrimitiveKind(
                profile.primitive_kind,
            ));
        }
        if factory.backend_id() != plan.backend_id {
            return Err(AdaptiveBoundsError::InternalInvariant(
                "运行计划与包围体后端工厂 ID 不一致",
            ));
        }
        let entries = collect_entries(entries)?;
        let input = AdaptiveBoundsFactoryInput::new(
            entries
                .iter()
                .map(|(id, bounds)| (id.clone(), *bounds))
                .collect(),
            plan,
            options,
        );
        let backend = factory.build(input)?;
        if backend.backend_id() != plan.backend_id
            || backend.spatial_structure().id != plan.backend_id
        {
            return Err(AdaptiveBoundsError::InternalInvariant(
                "包围体后端未遵守工厂和结构描述符 ID 合同",
            ));
        }
        Ok(Self {
            backend,
            entries,
            plan,
            options,
        })
    }

    /// 当前实际采用的索引计划。
    pub const fn plan(&self) -> crate::SpatialRuntimePlan {
        self.plan
    }
    /// 返回可用的旧运行时载体计划。
    pub fn legacy_plan(&self) -> Option<SpatialIndexPlan> {
        self.plan.legacy_plan()
    }

    /// 使用统一生命周期策略生成维护决策。
    pub fn maintenance_decision(
        &self,
        policy: SpatialLifecyclePolicy,
        changes: SpatialChangeSet,
        health: SpatialIndexHealth,
    ) -> SpatialMaintenanceDecision {
        policy.decide_runtime(self.plan, changes, health)
    }

    pub fn bounds(&self, id: &I) -> Option<&AABB> {
        self.entries.get(id)
    }

    pub fn contains(&self, id: &I) -> bool {
        self.entries.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn rebuild_from(
        &self,
        entries: &BTreeMap<I, AABB>,
    ) -> Result<Box<dyn AdaptiveBoundsBackendPort<I>>, AdaptiveBoundsError> {
        self.backend.rebuild(self.plan, entries, self.options)
    }
}

fn collect_entries<I: Ord>(
    entries: impl IntoIterator<Item = (I, AABB)>,
) -> Result<BTreeMap<I, AABB>, AdaptiveBoundsError> {
    let mut result = BTreeMap::new();
    for (id, bounds) in entries {
        if result.insert(id, bounds).is_some() {
            return Err(AdaptiveBoundsError::DuplicateId);
        }
    }
    Ok(result)
}

fn build_backend<I: Ord + Clone + 'static>(
    plan: crate::SpatialRuntimePlan,
    entries: &BTreeMap<I, AABB>,
    options: AdaptiveBoundsOptions,
) -> Result<Box<dyn AdaptiveBoundsBackendPort<I>>, AdaptiveBoundsError> {
    factory::build_bounds_backend(plan, entries, options)
}
