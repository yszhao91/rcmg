//! 固定端点已拆分图，不在测试里实现另一求交器；CAD端到端另验原TX。
use super::*;
use crate::planar_arrangement::{PlanarArrangementOptions, build_planar_arrangement};
use alloc::vec;
#[derive(Clone)]
struct Segment([f32; 2], [f32; 2]);
impl PlanarArrangementCurve for Segment {
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn self_intersections(
        &self,
        tolerance: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        // 本夹具本身就是非零Line；调用同一Owner的单射证明，不能默认空列表假定获证。
        let p = |xy: [f32; 2]| rcmg_core::XYZ::new(xy[0], xy[1], 0.);
        rcmg_curve::ParametricCurve::Line {
            start: p(self.0),
            end: p(self.1),
        }
        .self_intersections(tolerance)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        core::array::from_fn(|a| self.0[a] + (self.1[a] - self.0[a]) * t)
    }
    fn derivative(&self, _: f32) -> [f32; 2] {
        core::array::from_fn(|a| self.1[a] - self.0[a])
    }
    fn intersections(
        &self,
        other_curve: &Self,
        _: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        Ok(crate::planar_arrangement::query_fixture_report(
            Vec::new(),
            self.parameter_range(),
            other_curve.parameter_range(),
        ))
    }
}
fn input(pairs: &[[[f32; 2]; 2]]) -> Vec<PlanarCurveInput<usize, Segment>> {
    pairs
        .iter()
        .enumerate()
        .map(|(source_id, [a, b])| PlanarCurveInput {
            source_id,
            curve: Segment(*a, *b),
        })
        .collect()
}
fn square(a: f32, b: f32) -> [[[f32; 2]; 2]; 4] {
    [
        [[a, a], [b, a]],
        [[b, a], [b, b]],
        [[b, b], [a, b]],
        [[a, b], [a, a]],
    ]
}
#[test]
fn true_nested_dcel_yields_annulus_and_independent_inner_region_without_deleting_either() {
    let pairs = square(-2., 2.)
        .into_iter()
        .chain(square(-1., 1.))
        .collect::<Vec<_>>();
    let inputs = input(&pairs);
    let graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
    assert_eq!(graph.faces.len(), 2);
    assert!(graph.diagnostics.is_empty());
    let regions = planar_region_boundaries(&inputs, &graph, 4096).unwrap();
    assert_eq!(regions.len(), 2);
    assert_eq!(regions.iter().filter(|r| r.inner.len() == 1).count(), 1);
    assert_eq!(regions.iter().filter(|r| r.inner.is_empty()).count(), 1);
    assert!(regions.iter().all(|r| r.outer.len() == 4));
    assert_eq!(graph.faces.iter().map(|f| f.signed_area).sum::<f32>(), 16.);
}
#[test]
fn genuine_dangling_branch_twins_do_not_become_face_boundary_or_disappear_from_original_graph() {
    let pairs = square(-2., 2.)
        .into_iter()
        .chain([[[-2., -2.], [0., 0.]]])
        .collect::<Vec<_>>();
    let inputs = input(&pairs);
    let graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
    let regions = planar_region_boundaries(&inputs, &graph, 4096).unwrap();
    assert_eq!(regions.len(), 1);
    assert_eq!(regions[0].outer.len(), 4);
    assert!(
        regions[0]
            .outer
            .iter()
            .all(|&h| graph.half_edges[h].source_id != 4)
    );
    assert_eq!(
        graph.half_edges.iter().filter(|h| h.source_id == 4).count(),
        2,
        "残枝仍是真实Edge来源"
    );
}
#[test]
fn pre_split_bowtie_has_two_regions_and_invalid_native_twin_or_budget_is_not_repaired() {
    let inputs = input(&[
        [[-2., -1.], [0., 0.]],
        [[0., 0.], [2., 1.]],
        [[2., 1.], [-2., 1.]],
        [[-2., 1.], [0., 0.]],
        [[0., 0.], [2., -1.]],
        [[2., -1.], [-2., -1.]],
    ]);
    let mut graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
    assert_eq!(graph.faces.len(), 2);
    let regions = planar_region_boundaries(&inputs, &graph, 4096).unwrap();
    assert_eq!(regions.len(), 2);
    assert!(
        regions
            .iter()
            .all(|r| r.outer.len() == 3 && r.inner.is_empty())
    );
    assert_eq!(
        planar_region_boundaries(&inputs, &graph, 1).unwrap_err(),
        PlanarRegionBoundaryError::Budget
    );
    graph.half_edges[0].parameter_start = f32::NAN;
    assert_eq!(
        planar_region_boundaries(&inputs, &graph, 4096).unwrap_err(),
        PlanarRegionBoundaryError::Uncertified
    );
    assert_eq!(
        planar_region_boundaries::<usize, Segment>(&[], &PlanarArrangement::default(), 0).unwrap(),
        vec![]
    );
}

#[test]
fn a_real_outer_to_hole_bridge_leaves_two_closed_net_rings_and_preserves_the_original_loose_edge() {
    for reverse in [false, true] {
        // 仅预拆真实端点，Segment策略不实现求交；CAD原boundary测试另覆盖实际TX。
        let mut pairs = vec![
            [[-2., -2.], [2., -2.]],
            [[2., -2.], [2., 2.]],
            [[2., 2.], [-2., 2.]],
            [[-2., 2.], [-2., 0.]],
            [[-2., 0.], [-2., -2.]],
            [[-1., -1.], [1., -1.]],
            [[1., -1.], [1., 1.]],
            [[1., 1.], [-1., 1.]],
            [[-1., 1.], [-1., 0.]],
            [[-1., 0.], [-1., -1.]],
            [[-2., 0.], [-1., 0.]],
        ];
        if reverse {
            pairs[10].reverse();
        }
        let inputs = input(&pairs);
        let graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
        assert_eq!(graph.faces.len(), 2);
        let original_edges = graph.half_edges.clone();
        let mut areas = graph
            .faces
            .iter()
            .map(|f| f.signed_area)
            .collect::<Vec<_>>();
        areas.sort_by(f32::total_cmp);
        assert_eq!(areas, vec![4., 12.]);
        let regions = planar_region_boundaries(&inputs, &graph, 4096).unwrap();
        let annulus = regions.iter().find(|r| r.inner.len() == 1).unwrap();
        assert_eq!((annulus.outer.len(), annulus.inner[0].len()), (5, 5));
        assert_eq!(regions.iter().filter(|r| r.inner.is_empty()).count(), 1);
        for region in &regions {
            for ring in core::iter::once(&region.outer).chain(&region.inner) {
                for at in 0..ring.len() {
                    let a = &graph.half_edges[ring[at]];
                    let b = &graph.half_edges[ring[(at + 1) % ring.len()]];
                    assert_eq!(a.target, b.origin);
                    assert_ne!(a.source_id, 10, "真桥仍有Edge身份，但不参与面闭环");
                }
            }
        }
        assert_eq!(
            graph
                .half_edges
                .iter()
                .filter(|h| h.source_id == 10)
                .count(),
            2
        );
        assert_eq!(graph.half_edges, original_edges);
    }
}

#[path = "tests/point_touch.rs"]
mod point_touch;
