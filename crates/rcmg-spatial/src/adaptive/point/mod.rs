//! 根据点查询负载在 KD-tree 与 Uniform Grid 之间选择后端。

mod factory;
mod mutation;
mod query;
mod runtime;
mod types;

use alloc::{boxed::Box, collections::BTreeMap};

use rcmg_core::XYZ;

use crate::{
    AABB, SpatialChangeSet, SpatialIndexHealth, SpatialIndexPlan, SpatialIndexSelector,
    SpatialLifecyclePolicy, SpatialMaintenanceDecision, SpatialPrimitiveKind, SpatialRuntimePlan,
    SpatialWorkloadProfile,
};

pub use factory::AdaptivePointFactoryInput;
pub use runtime::{AdaptivePointBackendPort, PointBackendMutation};
pub use types::{AdaptivePointError, AdaptivePointOptions, PointEntryRef, PointQueryHit};

const POINT_BACKEND_IDS: &[&str] = &["metric.kd_tree", "broad_phase.uniform_grid"];

/// 只保存稳定 ID 与点代理的自适应点索引。
#[derive(Debug, Clone)]
pub struct AdaptivePointIndex<I> {
    pub(crate) backend: Box<dyn AdaptivePointBackendPort<I>>,
    pub(crate) entries: BTreeMap<I, XYZ<f32>>,
    plan: SpatialRuntimePlan,
    options: AdaptivePointOptions,
}

impl<I: Ord + Clone + 'static> AdaptivePointIndex<I> {
    /// 根据业务无关负载画像构建点索引。
    pub fn build(
        profile: SpatialWorkloadProfile,
        entries: impl IntoIterator<Item = (I, XYZ<f32>)>,
        options: AdaptivePointOptions,
    ) -> Result<Self, AdaptivePointError> {
        if profile.primitive_kind != SpatialPrimitiveKind::Point {
            return Err(AdaptivePointError::IncompatiblePrimitiveKind(
                profile.primitive_kind,
            ));
        }
        let selection = SpatialIndexSelector::select_catalog_available(profile, POINT_BACKEND_IDS)?;
        let plan = SpatialRuntimePlan::from_catalog_selection(selection, profile.optimization);
        let entries = collect_entries(entries)?;
        let backend = build_backend(plan, &entries, options)?;
        Ok(Self {
            backend,
            entries,
            plan,
            options,
        })
    }

    /// 使用第三方类型化工厂构建运行期后端。
    pub fn build_with_factory<F>(
        profile: SpatialWorkloadProfile,
        entries: impl IntoIterator<Item = (I, XYZ<f32>)>,
        options: AdaptivePointOptions,
        plan: SpatialRuntimePlan,
        factory: &F,
    ) -> Result<Self, AdaptivePointError>
    where
        F: rcmg_core::StructureBackendFactory<
                Input = AdaptivePointFactoryInput<I>,
                Output = Box<dyn AdaptivePointBackendPort<I>>,
                Error = AdaptivePointError,
            > + ?Sized,
    {
        if profile.primitive_kind != SpatialPrimitiveKind::Point {
            return Err(AdaptivePointError::IncompatiblePrimitiveKind(
                profile.primitive_kind,
            ));
        }
        profile.validate()?;
        let backend_id = factory.backend_id();
        if plan.backend_id != backend_id {
            return Err(AdaptivePointError::InternalInvariant(
                "外部运行计划与点工厂后端 ID 不一致",
            ));
        }
        let entries = collect_entries(entries)?;
        let input = AdaptivePointFactoryInput::from_entries(
            entries
                .iter()
                .map(|(id, point)| (id.clone(), *point))
                .collect(),
            options,
        );
        let backend = factory.build(input)?;
        if backend.backend_id() != backend_id {
            return Err(AdaptivePointError::InternalInvariant(
                "点工厂返回的后端 ID 与工厂登记不一致",
            ));
        }
        if backend.spatial_structure().id != backend_id {
            return Err(AdaptivePointError::InternalInvariant(
                "点后端描述符 ID 与工厂登记不一致",
            ));
        }
        Ok(Self {
            backend,
            entries,
            plan,
            options,
        })
    }

    /// 当前实际采用的后端与维护计划。
    pub const fn plan(&self) -> SpatialRuntimePlan {
        self.plan
    }

    /// 返回可用的旧运行时载体计划；自定义后端返回 `None`。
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

    /// 返回稳定 ID 对应的点。
    pub fn point(&self, id: &I) -> Option<XYZ<f32>> {
        self.entries.get(id).copied()
    }

    /// 判断稳定 ID 是否存在。
    pub fn contains(&self, id: &I) -> bool {
        self.entries.contains_key(id)
    }

    /// 索引条目数量。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 索引是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn rebuild_from(
        &self,
        entries: &BTreeMap<I, XYZ<f32>>,
    ) -> Result<Box<dyn AdaptivePointBackendPort<I>>, AdaptivePointError> {
        self.backend.rebuild(entries, self.options)
    }
}

fn collect_entries<I: Ord>(
    entries: impl IntoIterator<Item = (I, XYZ<f32>)>,
) -> Result<BTreeMap<I, XYZ<f32>>, AdaptivePointError> {
    let mut result = BTreeMap::new();
    for (id, point) in entries {
        validate_point(point)?;
        if result.insert(id, point).is_some() {
            return Err(AdaptivePointError::DuplicateId);
        }
    }
    Ok(result)
}

fn build_backend<I: Ord + Clone + 'static>(
    plan: SpatialRuntimePlan,
    entries: &BTreeMap<I, XYZ<f32>>,
    options: AdaptivePointOptions,
) -> Result<Box<dyn AdaptivePointBackendPort<I>>, AdaptivePointError> {
    factory::build_point_backend(plan, entries, options)
}

pub(crate) fn validate_point(point: XYZ<f32>) -> Result<(), AdaptivePointError> {
    [point.x, point.y, point.z]
        .into_iter()
        .all(f32::is_finite)
        .then_some(())
        .ok_or(AdaptivePointError::InvalidQuery("点坐标必须为有限数"))
}

pub(crate) fn point_bounds(point: XYZ<f32>) -> AABB {
    AABB::from_min_max(point, point)
}
