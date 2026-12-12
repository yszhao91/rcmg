//! 曲线对局部重算、全局 DCEL 确定性重装的增量缓存。

use alloc::{collections::BTreeMap, collections::BTreeSet, vec::Vec};
use core::fmt::Display;

use super::components::{PlanarComponent, build_all, merge, rebuild_affected};
use super::connections::{PlanarConnectionPolicy, ToleranceConnections};
use super::intersections::{PlanarIntersectionRecords, collect_with_connections};
mod assembly;
mod update;
use super::location::{PlanarPointLocation, locate_planar_point_map};
use super::types::{
    PlanarArrangement, PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput,
};

/// 对缓存曲线集合的一次变更。
#[derive(Debug, Clone)]
pub enum PlanarCurveChange<I, C> {
    /// 新增曲线或替换同 ID 曲线。
    Upsert(PlanarCurveInput<I, C>),
    /// 删除稳定 ID 对应的曲线。
    Remove(I),
}

/// 增量更新的可审计工作量报告。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlanarIncrementalReport {
    /// 实际发生变化的来源数量。
    pub changed_sources: usize,
    /// 重新计算的单曲线自交数量。
    pub recomputed_self_queries: usize,
    /// 重新计算的曲线对数量。
    pub recomputed_pair_queries: usize,
    /// 未受影响并复用的曲线对证据数量。
    pub reused_pair_relations: usize,
    /// 当前阶段是否重新装配了完整 DCEL 图。
    pub graph_rebuilt: bool,
    /// 本次重新构建的来源连通分量数量。
    pub rebuilt_components: usize,
    /// 直接复用既有 DCEL 的连通分量数量。
    pub reused_components: usize,
}

/// 保存曲线、求交证据和最新 DCEL 的增量平面排列缓存。
#[derive(Debug, Clone)]
pub struct PlanarArrangementCache<I, C, P = ToleranceConnections> {
    connections: P,
    pub(super) curves: BTreeMap<I, C>,
    pub(super) records: PlanarIntersectionRecords<I>,
    arrangement: PlanarArrangement<I>,
    pub(super) components: Vec<PlanarComponent<I>>,
    options: PlanarArrangementOptions,
}

impl<I, C, P> PlanarArrangementCache<I, C, P>
where
    P: PlanarConnectionPolicy<I, C>,
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
{
    /// 从完整曲线快照建立缓存。
    pub fn build_with_connections(
        inputs: impl IntoIterator<Item = PlanarCurveInput<I, C>>,
        options: PlanarArrangementOptions,
        connections: P,
    ) -> Self {
        let curves = inputs
            .into_iter()
            .map(|input| (input.source_id, input.curve))
            .collect::<BTreeMap<_, _>>();
        let snapshot = snapshot(&curves);
        let records =
            collect_with_connections(&snapshot, options.tolerance.max(1.0e-7), &connections);
        let port_limit = connections.max_ports();
        Self::from_prequeried(curves, records, options, connections, port_limit)
    }

    /// 最新平面排列的只读视图。
    pub fn arrangement(&self) -> &PlanarArrangement<I> {
        &self.arrangement
    }

    /// 当前独立来源连通分量数量。
    pub fn component_count(&self) -> usize {
        self.components.len()
    }

    /// 使用当前增量曲线快照执行曲线感知点定位，不复制曲线集合。
    pub fn locate_point(&self, point: [f32; 2], tolerance: f32) -> PlanarPointLocation {
        locate_planar_point_map(
            &self.arrangement,
            &self.curves,
            point,
            tolerance.max(self.options.tolerance),
        )
    }
}

impl<I, C> PlanarArrangementCache<I, C, ToleranceConnections>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
{
    /// 原默认容差入口；静态零尺寸策略保原行为。
    pub fn build(
        inputs: impl IntoIterator<Item = PlanarCurveInput<I, C>>,
        options: PlanarArrangementOptions,
    ) -> Self {
        Self::build_with_connections(inputs, options, ToleranceConnections)
    }
}

fn snapshot<I: Clone, C: Clone>(curves: &BTreeMap<I, C>) -> Vec<PlanarCurveInput<I, C>> {
    curves
        .iter()
        .map(|(source_id, curve)| PlanarCurveInput {
            source_id: source_id.clone(),
            curve: curve.clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    struct CircleCurve {
        radius: f32,
    }

    impl PlanarArrangementCurve for CircleCurve {
        fn parameter_range(&self) -> (f32, f32) {
            (0.0, core::f32::consts::TAU)
        }
        fn point(&self, parameter: f32) -> [f32; 2] {
            [self.radius * parameter.cos(), self.radius * parameter.sin()]
        }
        fn derivative(&self, parameter: f32) -> [f32; 2] {
            [
                -self.radius * parameter.sin(),
                self.radius * parameter.cos(),
            ]
        }
        fn is_closed(&self) -> bool {
            true
        }
        fn intersections(
            &self,
            _other: &Self,
            _tolerance: f32,
        ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError>
        {
            Ok(crate::planar_arrangement::query_fixture_report(
                Vec::new(),
                self.parameter_range(),
                _other.parameter_range(),
            ))
        }
    }

    fn nested_cache() -> PlanarArrangementCache<String, CircleCurve> {
        PlanarArrangementCache::build(
            [
                PlanarCurveInput {
                    source_id: "outer".into(),
                    curve: CircleCurve { radius: 2.0 },
                },
                PlanarCurveInput {
                    source_id: "inner".into(),
                    curve: CircleCurve { radius: 0.5 },
                },
            ],
            PlanarArrangementOptions::default(),
        )
    }

    fn assert_nested_regions(cache: &PlanarArrangementCache<String, CircleCurve>) {
        assert_eq!(cache.arrangement().faces.len(), 2);
        assert_eq!(
            cache
                .arrangement()
                .faces
                .iter()
                .filter(|face| !face.inner_cycles.is_empty())
                .count(),
            1,
        );
        let PlanarPointLocation::Face { face: annulus } = cache.locate_point([1.5, 0.0], 1.0e-5)
        else {
            panic!("annulus should locate to a face")
        };
        let PlanarPointLocation::Face { face: center } = cache.locate_point([0.0, 0.0], 1.0e-5)
        else {
            panic!("center should locate to a face")
        };
        assert_ne!(annulus, center);
    }

    #[test]
    fn component_merge_reassembles_global_nested_faces() {
        let mut cache = nested_cache();
        assert_nested_regions(&cache);
        let report = cache.update([PlanarCurveChange::Upsert(PlanarCurveInput {
            source_id: "inner".into(),
            curve: CircleCurve { radius: 0.75 },
        })]);
        assert_eq!(report.rebuilt_components, 1);
        assert_eq!(report.reused_components, 1);
        assert_nested_regions(&cache);
    }
}

#[cfg(test)]
mod event_ports_tests;
