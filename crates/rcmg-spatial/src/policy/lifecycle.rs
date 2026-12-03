use super::{SpatialIndexPlan, SpatialRuntimePlan, SpatialUpdateStrategy};

/// 一次数据提交相对当前索引发生的变化。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpatialChangeSet {
    pub total_entries: usize,
    pub inserted: usize,
    pub removed: usize,
    pub moved: usize,
    /// 有限根范围是否已经失效，仅对有界索引有意义。
    pub world_bounds_changed: bool,
}

impl SpatialChangeSet {
    pub const fn is_empty(self) -> bool {
        self.inserted == 0 && self.removed == 0 && self.moved == 0
    }

    pub const fn topology_changed(self) -> bool {
        self.inserted > 0 || self.removed > 0
    }

    pub fn changed_fraction(self) -> f32 {
        if self.total_entries == 0 {
            return if self.is_empty() { 0.0 } else { 1.0 };
        }
        (self.inserted + self.removed + self.moved) as f32 / self.total_entries as f32
    }
}

/// 可选的索引质量观测，用于把经验阈值与算法实现解耦。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialIndexHealth {
    pub maintenance_count: u32,
    /// 构建完成时的遍历成本估计。
    pub baseline_cost: f32,
    /// 当前遍历成本估计。
    pub current_cost: f32,
}

impl SpatialIndexHealth {
    pub fn cost_ratio(self) -> f32 {
        if self.baseline_cost.is_finite() && self.baseline_cost > 0.0 {
            self.current_cost / self.baseline_cost
        } else {
            1.0
        }
    }
}

impl Default for SpatialIndexHealth {
    fn default() -> Self {
        Self {
            maintenance_count: 0,
            baseline_cost: 1.0,
            current_cost: 1.0,
        }
    }
}

/// 决定 refit、增量更新和重建边界的通用策略。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialLifecyclePolicy {
    pub max_maintenance_before_rebuild: u32,
    pub rebuild_changed_fraction: f32,
    pub rebuild_cost_ratio: f32,
}

impl Default for SpatialLifecyclePolicy {
    fn default() -> Self {
        Self {
            max_maintenance_before_rebuild: 64,
            rebuild_changed_fraction: 0.30,
            rebuild_cost_ratio: 1.60,
        }
    }
}

/// 调用方下一步应执行的索引维护动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialMaintenanceAction {
    Reuse,
    Refit,
    IncrementalUpdate,
    Rebalance,
    Rebuild,
}

/// 维护决策的主要原因，可直接用于诊断和性能遥测。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialMaintenanceReason {
    NoChanges,
    ImmutableIndexChanged,
    BoundsOnlyChange,
    TopologyChanged,
    AppendOnlyChange,
    IncrementalChange,
    WorldBoundsInvalidated,
    ChangeRatioExceeded,
    QualityDegraded,
    MaintenanceBudgetExceeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialMaintenanceDecision {
    pub action: SpatialMaintenanceAction,
    pub reason: SpatialMaintenanceReason,
}

impl SpatialLifecyclePolicy {
    /// 根据选择计划、变化量和质量观测生成可审计维护决策。
    pub fn decide(
        self,
        plan: SpatialIndexPlan,
        changes: SpatialChangeSet,
        health: SpatialIndexHealth,
    ) -> SpatialMaintenanceDecision {
        self.decide_runtime(plan.into(), changes, health)
    }

    /// 根据开放运行计划生成维护决策。
    pub fn decide_runtime(
        self,
        plan: SpatialRuntimePlan,
        changes: SpatialChangeSet,
        health: SpatialIndexHealth,
    ) -> SpatialMaintenanceDecision {
        if changes.is_empty() {
            return decision(
                SpatialMaintenanceAction::Reuse,
                SpatialMaintenanceReason::NoChanges,
            );
        }
        if changes.world_bounds_changed && plan.backend_id == "range.loose_octree" {
            return decision(
                SpatialMaintenanceAction::Rebuild,
                SpatialMaintenanceReason::WorldBoundsInvalidated,
            );
        }
        if changes.changed_fraction() >= self.rebuild_changed_fraction {
            return decision(
                SpatialMaintenanceAction::Rebuild,
                SpatialMaintenanceReason::ChangeRatioExceeded,
            );
        }
        if health.cost_ratio() >= self.rebuild_cost_ratio {
            return decision(
                SpatialMaintenanceAction::Rebuild,
                SpatialMaintenanceReason::QualityDegraded,
            );
        }
        if health.maintenance_count >= self.max_maintenance_before_rebuild {
            let action = if plan.update == SpatialUpdateStrategy::AppendThenRebalance {
                SpatialMaintenanceAction::Rebalance
            } else {
                SpatialMaintenanceAction::Rebuild
            };
            return decision(action, SpatialMaintenanceReason::MaintenanceBudgetExceeded);
        }

        match plan.update {
            SpatialUpdateStrategy::Immutable | SpatialUpdateStrategy::RebuildOnChange => decision(
                SpatialMaintenanceAction::Rebuild,
                SpatialMaintenanceReason::ImmutableIndexChanged,
            ),
            SpatialUpdateStrategy::RefitThenRebuild if changes.topology_changed() => decision(
                SpatialMaintenanceAction::Rebuild,
                SpatialMaintenanceReason::TopologyChanged,
            ),
            SpatialUpdateStrategy::RefitThenRebuild => decision(
                SpatialMaintenanceAction::Refit,
                SpatialMaintenanceReason::BoundsOnlyChange,
            ),
            SpatialUpdateStrategy::AppendThenRebalance
                if changes.removed > 0 || changes.moved > 0 =>
            {
                decision(
                    SpatialMaintenanceAction::Rebuild,
                    SpatialMaintenanceReason::TopologyChanged,
                )
            }
            SpatialUpdateStrategy::AppendThenRebalance => decision(
                SpatialMaintenanceAction::IncrementalUpdate,
                SpatialMaintenanceReason::AppendOnlyChange,
            ),
            SpatialUpdateStrategy::Incremental => decision(
                SpatialMaintenanceAction::IncrementalUpdate,
                SpatialMaintenanceReason::IncrementalChange,
            ),
        }
    }
}

const fn decision(
    action: SpatialMaintenanceAction,
    reason: SpatialMaintenanceReason,
) -> SpatialMaintenanceDecision {
    SpatialMaintenanceDecision { action, reason }
}
