//! 原Records借用关联与构图split出现；记录引用不是跨record几何同一性证书。
use super::super::types::PlanarCurveIntersection;

/// 只借原缓存键和该hit本身；缓存变更不能与本借用并存，不另造持久/坐标身份。
pub(in crate::planar_arrangement) enum EventRef<'a, I> {
    SelfHit {
        source: &'a I,
        hit: &'a PlanarCurveIntersection,
    },
    Pair {
        sources: &'a (I, I),
        hit: &'a PlanarCurveIntersection,
        slot: usize,
    },
}
impl<I> Copy for EventRef<'_, I> {}
impl<I> Clone for EventRef<'_, I> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, I> EventRef<'a, I> {
    pub(in crate::planar_arrangement) fn source(self, side: usize) -> &'a I {
        match (self, side) {
            (Self::SelfHit { source, .. }, 0 | 1) => source,
            (Self::Pair { sources, .. }, 0) => &sources.0,
            (Self::Pair { sources, .. }, 1) => &sources.1,
            _ => unreachable!("apply只构造原record的两个侧端口"),
        }
    }
    pub(in crate::planar_arrangement) fn hit(self) -> &'a PlanarCurveIntersection {
        match self {
            Self::SelfHit { hit, .. } | Self::Pair { hit, .. } => hit,
        }
    }
}

/// 每个原出现独立保留；默认代表参数向量可以去重，本向量不合并事件或来源端口。
pub(in crate::planar_arrangement) enum SplitOccurrence<'a, I> {
    DomainStart(f32),
    DomainEnd(f32),
    ClosedAuxiliary(f32),
    Intersection { event: EventRef<'a, I>, side: usize },
}
impl<I: PartialEq> SplitOccurrence<'_, I> {
    /// 原build实际消费的参数投影；事件侧必须仍属于当前source，不能混用另一侧参数。
    pub(in crate::planar_arrangement) fn parameter_for(&self, source: &I) -> f32 {
        match self {
            Self::DomainStart(t) | Self::DomainEnd(t) | Self::ClosedAuxiliary(t) => *t,
            Self::Intersection { event, side } => {
                debug_assert!(
                    event.source(*side) == source,
                    "split端口与原source关联不一致"
                );
                match side {
                    0 => event.hit().first_parameter,
                    1 => event.hit().second_parameter,
                    _ => unreachable!("apply只构造原record的两个侧端口"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
