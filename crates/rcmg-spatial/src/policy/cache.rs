use super::{
    SpatialIndexPlan, SpatialIndexSelector, SpatialProfileError, SpatialUpdateStrategy,
    SpatialWorkloadProfile,
};

/// 领域数据源传给空间索引缓存的单调版本。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpatialSourceRevision {
    /// primitive 集合或稳定 ID 发生变化。
    pub topology: u64,
    /// primitive 的局部几何或包围盒发生变化。
    pub geometry: u64,
    /// 世界变换发生变化，局部几何保持不变。
    pub transform: u64,
}

/// 已构建索引对应的负载画像和数据版本快照。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialIndexStamp {
    pub profile: SpatialWorkloadProfile,
    pub plan: SpatialIndexPlan,
    pub revision: SpatialSourceRevision,
}

impl SpatialIndexStamp {
    pub fn new(
        profile: SpatialWorkloadProfile,
        revision: SpatialSourceRevision,
    ) -> Result<Self, SpatialProfileError> {
        Ok(Self {
            profile,
            plan: SpatialIndexSelector::select(profile)?,
            revision,
        })
    }

    /// 将缓存快照与最新数据比较，返回最小安全维护动作。
    pub fn compare(
        self,
        profile: SpatialWorkloadProfile,
        revision: SpatialSourceRevision,
    ) -> Result<SpatialCacheDecision, SpatialProfileError> {
        let next_plan = SpatialIndexSelector::select(profile)?;
        if self.profile != profile || self.plan.kind != next_plan.kind {
            return Ok(decision(
                SpatialCacheAction::Rebuild,
                SpatialCacheReason::ProfileChanged,
            ));
        }
        if self.revision.topology != revision.topology {
            return Ok(for_change(
                next_plan.update,
                SpatialCacheReason::TopologyChanged,
                false,
            ));
        }
        if self.revision.geometry != revision.geometry {
            return Ok(for_change(
                next_plan.update,
                SpatialCacheReason::GeometryChanged,
                true,
            ));
        }
        if self.revision.transform != revision.transform {
            return Ok(for_change(
                next_plan.update,
                SpatialCacheReason::TransformChanged,
                true,
            ));
        }
        Ok(decision(
            SpatialCacheAction::Reuse,
            SpatialCacheReason::RevisionMatched,
        ))
    }

    /// 提交维护完成后的新快照。
    pub fn advanced(
        self,
        profile: SpatialWorkloadProfile,
        revision: SpatialSourceRevision,
    ) -> Result<Self, SpatialProfileError> {
        Self::new(profile, revision)
    }
}

/// 缓存针对新数据需要执行的动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialCacheAction {
    Reuse,
    Refit,
    IncrementalUpdate,
    Rebuild,
}

/// 缓存动作的可诊断原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialCacheReason {
    RevisionMatched,
    ProfileChanged,
    TopologyChanged,
    GeometryChanged,
    TransformChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialCacheDecision {
    pub action: SpatialCacheAction,
    pub reason: SpatialCacheReason,
}

fn for_change(
    update: SpatialUpdateStrategy,
    reason: SpatialCacheReason,
    bounds_only: bool,
) -> SpatialCacheDecision {
    let action = match update {
        SpatialUpdateStrategy::RefitThenRebuild if bounds_only => SpatialCacheAction::Refit,
        SpatialUpdateStrategy::Incremental | SpatialUpdateStrategy::AppendThenRebalance => {
            SpatialCacheAction::IncrementalUpdate
        }
        SpatialUpdateStrategy::Immutable
        | SpatialUpdateStrategy::RefitThenRebuild
        | SpatialUpdateStrategy::RebuildOnChange => SpatialCacheAction::Rebuild,
    };
    decision(action, reason)
}

const fn decision(action: SpatialCacheAction, reason: SpatialCacheReason) -> SpatialCacheDecision {
    SpatialCacheDecision { action, reason }
}
