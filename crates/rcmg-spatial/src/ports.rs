//! 面向调用方的能力型空间索引接口。
//!
//! trait 按查询语义拆分，不把所有算法压入一个万能接口。

use alloc::vec::Vec;

use rcmg_core::{FloatScalar, XYZ};
use rcmg_geometry::ConvexVolume;

use crate::{
    AABB, AdaptiveBoundsError, AdaptiveBoundsIndex, AdaptivePartitionIndex, AdaptivePointError,
    AdaptivePointIndex, BvhIndex, DynamicAabbTree, EventCalendarError, EventTime, KdTree,
    KineticEventCalendar, OctreeIndex, PackedRTree, PlanePartitionPrimitive, PlaneRelation,
    PointEntryRef, PointQueryHit, RStarTree, SpatialIndexPlan, SpatialRuntimePlan,
    SpatialStructureDescriptor, SweepAndPruneIndex, SweptBvhError, SweptBvhIndex,
    TemporalIntervalError, TemporalIntervalIndex, TimeInterval, UniformGridIndex,
    spatial_structure_descriptor,
};

/// 时间事件队列返回的稳定 ID、事件时间与载荷记录。
pub type TemporalEvent<I, P> = (I, EventTime, P);

/// 返回具体结构的机器可读合同，不要求调用方了解实现类型。
pub trait SpatialStructureView {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor;
}

/// 所有可诊断空间索引共有的计划视图。
pub trait SpatialIndexView {
    /// 返回开放式后端、更新策略和选择原因。
    fn spatial_runtime_plan(&self) -> SpatialRuntimePlan;

    /// 返回可用的旧运行时载体计划；自定义后端返回 `None`。
    fn spatial_plan(&self) -> Option<SpatialIndexPlan> {
        self.spatial_runtime_plan().legacy_plan()
    }
}

/// AABB、球体和射线候选查询能力。
pub trait BoundsQueryIndex<I>: SpatialIndexView {
    /// 查询失败类型。
    type Error;

    /// 查询与 AABB 相交的稳定 ID。
    fn query_bounds(&self, bounds: &AABB) -> Result<Vec<&I>, Self::Error>;

    /// 查询与球体相交的稳定 ID。
    fn query_sphere_ids(&self, center: XYZ<f32>, radius: f32) -> Result<Vec<&I>, Self::Error>;

    /// 查询有限射线段穿过的稳定 ID。
    fn query_ray_ids(
        &self,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
        max_distance: f32,
    ) -> Result<Vec<&I>, Self::Error>;

    /// 查询与有限凸体相交的稳定 ID。
    fn query_volume_ids(&self, volume: &ConvexVolume) -> Result<Vec<&I>, Self::Error>;
}

/// 最近邻、半径和范围点查询能力。
pub trait PointQueryIndex<I>: SpatialIndexView {
    /// 查询失败类型。
    type Error;

    /// 查询最近点。
    fn nearest_point(&self, target: XYZ<f32>) -> Result<Option<PointQueryHit<'_, I>>, Self::Error>;

    /// 查询最近的若干点。
    fn nearest_points(
        &self,
        target: XYZ<f32>,
        count: usize,
    ) -> Result<Vec<PointQueryHit<'_, I>>, Self::Error>;

    /// 查询半径内的点。
    fn points_in_radius(
        &self,
        target: XYZ<f32>,
        radius: f32,
    ) -> Result<Vec<PointQueryHit<'_, I>>, Self::Error>;

    /// 查询轴对齐范围内的点。
    fn points_in_range(
        &self,
        minimum: XYZ<f32>,
        maximum: XYZ<f32>,
    ) -> Result<Vec<PointEntryRef<'_, I>>, Self::Error>;
}

/// 宽相候选对生成能力；调用方仍必须执行领域精确窄相。
pub trait CandidatePairIndex<I> {
    /// 返回去除自身配对和对称重复后的稳定 ID 对。
    fn candidate_pairs(&self) -> Vec<(&I, &I)>;
}

/// 时间点、时间窗与连续运动候选查询能力。
pub trait TemporalBoundsQueryIndex<I>: SpatialStructureView {
    /// 查询失败类型。
    type Error;

    /// 查询指定时间点与空间范围相交的稳定 ID。
    fn query_at_time(&self, time: f32, bounds: &AABB) -> Result<Vec<&I>, Self::Error>;

    /// 查询指定时间窗内与空间范围相交的稳定 ID。
    fn query_time_window(
        &self,
        interval: TimeInterval,
        bounds: &AABB,
    ) -> Result<Vec<&I>, Self::Error>;

    /// 查询时间窗内可能发生空间重叠的稳定 ID 对。
    fn temporal_candidate_pairs(
        &self,
        interval: TimeInterval,
    ) -> Result<Vec<(&I, &I)>, Self::Error>;
}

/// 时间有效窗 stabbing 与 overlap 查询能力。
pub trait TemporalIntervalQueryIndex<I>: SpatialStructureView {
    /// 查询失败类型。
    type Error;

    /// 查询指定时间点处于有效状态的稳定 ID。
    fn active_at(&self, time: f32) -> Result<Vec<&I>, Self::Error>;

    /// 查询与给定闭时间窗相交的稳定 ID。
    fn active_in(&self, interval: TimeInterval) -> Result<Vec<&I>, Self::Error>;
}

/// 动力学证书、接触切换和机构控制事件的确定性队列能力。
pub trait TemporalEventQueue<I>: SpatialStructureView {
    /// 事件载荷。
    type Payload;
    /// 队列错误。
    type Error;

    /// 返回下一事件时间。
    fn next_event_time(&self) -> Option<EventTime>;

    /// 移除并返回不晚于给定时刻的全部事件。
    fn drain_events_through(
        &mut self,
        time: EventTime,
    ) -> Result<Vec<TemporalEvent<I, Self::Payload>>, Self::Error>;
}

impl<I> CandidatePairIndex<I> for BvhIndex<I> {
    fn candidate_pairs(&self) -> Vec<(&I, &I)> {
        self.query_self_pairs()
    }
}

impl<I: Ord + Clone> CandidatePairIndex<I> for DynamicAabbTree<I> {
    fn candidate_pairs(&self) -> Vec<(&I, &I)> {
        self.query_self_pairs()
    }
}

impl<I: Ord + Clone> CandidatePairIndex<I> for PackedRTree<I> {
    fn candidate_pairs(&self) -> Vec<(&I, &I)> {
        self.query_self_pairs()
    }
}

impl<I: Ord + Clone> CandidatePairIndex<I> for RStarTree<I> {
    fn candidate_pairs(&self) -> Vec<(&I, &I)> {
        self.query_self_pairs()
    }
}

impl<I: Ord + Clone> CandidatePairIndex<I> for SweepAndPruneIndex<I> {
    fn candidate_pairs(&self) -> Vec<(&I, &I)> {
        self.query_pairs()
    }
}

impl<I: Ord + Clone> CandidatePairIndex<I> for SweptBvhIndex<I> {
    fn candidate_pairs(&self) -> Vec<(&I, &I)> {
        self.query_all_pairs()
    }
}

impl<I: Ord + Clone> TemporalBoundsQueryIndex<I> for SweptBvhIndex<I> {
    type Error = SweptBvhError;

    fn query_at_time(&self, time: f32, bounds: &AABB) -> Result<Vec<&I>, Self::Error> {
        SweptBvhIndex::query_at_time(self, time, bounds)
    }

    fn query_time_window(
        &self,
        interval: TimeInterval,
        bounds: &AABB,
    ) -> Result<Vec<&I>, Self::Error> {
        SweptBvhIndex::query_window(self, interval, bounds)
    }

    fn temporal_candidate_pairs(
        &self,
        interval: TimeInterval,
    ) -> Result<Vec<(&I, &I)>, Self::Error> {
        SweptBvhIndex::query_pairs(self, interval)
    }
}

impl<I: Ord + Clone> TemporalIntervalQueryIndex<I> for TemporalIntervalIndex<I> {
    type Error = TemporalIntervalError;

    fn active_at(&self, time: f32) -> Result<Vec<&I>, Self::Error> {
        TemporalIntervalIndex::query_time(self, time)
    }

    fn active_in(&self, interval: TimeInterval) -> Result<Vec<&I>, Self::Error> {
        Ok(TemporalIntervalIndex::query_interval(self, interval))
    }
}

impl<I: Ord + Clone, P> TemporalEventQueue<I> for KineticEventCalendar<I, P> {
    type Payload = P;
    type Error = EventCalendarError;

    fn next_event_time(&self) -> Option<EventTime> {
        self.peek_next().map(|(_, time, _)| time)
    }

    fn drain_events_through(
        &mut self,
        time: EventTime,
    ) -> Result<Vec<TemporalEvent<I, Self::Payload>>, Self::Error> {
        Ok(self.drain_through(time))
    }
}

macro_rules! impl_structure_view {
    ($type:ident, $id:literal) => {
        impl<I> SpatialStructureView for $type<I> {
            fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
                spatial_structure_descriptor($id).expect("内建空间索引必须登记空间结构目录")
            }
        }
    };
}

impl<I> SpatialStructureView for BvhIndex<I> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        let id = if self.tree().options().strategy == crate::BvhBuildStrategy::LinearMorton {
            "bounds.lbvh"
        } else {
            "bounds.bvh"
        };
        spatial_structure_descriptor(id).expect("内建 BVH 必须登记空间结构目录")
    }
}
impl_structure_view!(DynamicAabbTree, "broad_phase.dynamic_aabb_tree");
impl_structure_view!(PackedRTree, "range.packed_rtree");
impl_structure_view!(RStarTree, "range.rstar_tree");
impl_structure_view!(OctreeIndex, "range.loose_octree");
impl_structure_view!(KdTree, "metric.kd_tree");
impl_structure_view!(UniformGridIndex, "broad_phase.uniform_grid");
impl_structure_view!(SweepAndPruneIndex, "broad_phase.sweep_and_prune");
impl_structure_view!(SweptBvhIndex, "time.swept_bvh");
impl_structure_view!(TemporalIntervalIndex, "time.temporal_interval_tree");

impl<I, P> SpatialStructureView for KineticEventCalendar<I, P> {
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor("time.event_calendar")
            .expect("内建事件日历必须登记空间结构目录")
    }
}

/// 平面 BSP 分类能力。
pub trait PartitionQueryIndex<P, T: FloatScalar>: SpatialIndexView {
    /// 对点进行层次分类。
    fn classify_point(&self, point: XYZ<T>) -> Result<PlaneRelation, crate::PlaneBspBuildError>;

    /// 对 primitive 进行层次分类。
    fn classify_primitive(&self, primitive: &P)
    -> Result<PlaneRelation, crate::PlaneBspBuildError>;
}

mod adaptive;
