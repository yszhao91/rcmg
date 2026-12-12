//! 真实Skew f32输入与泛型策略：只抵消确证twin，不掩盖非有限积分。
use super::super::{
    PlanarArrangement, PlanarArrangementCache, PlanarArrangementCurve, PlanarArrangementOptions,
    PlanarCurveChange, PlanarCurveInput, PlanarDiagnosticCode, build_planar_arrangement,
};
use alloc::{rc::Rc, vec, vec::Vec};
use core::cell::Cell;

#[derive(Clone)]
struct Segment {
    a: [f32; 2],
    b: [f32; 2],
    weighted: bool,
    bad: u8,
    points: Rc<Cell<usize>>,
    derivatives: Rc<Cell<usize>>,
    domains: Rc<Cell<usize>>,
}
impl PlanarArrangementCurve for Segment {
    fn parameter_range(&self) -> (f32, f32) {
        self.domains.set(self.domains.get() + 1);
        (0., 1.)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        self.points.set(self.points.get() + 1);
        if self.bad == 1 && t == 0.5 {
            return [f32::NAN, 0.];
        }
        core::array::from_fn(|axis| {
            if self.weighted {
                self.a[axis] * (1. - t) + self.b[axis] * t
            } else {
                self.a[axis] + (self.b[axis] - self.a[axis]) * t
            }
        })
    }
    fn derivative(&self, t: f32) -> [f32; 2] {
        self.derivatives.set(self.derivatives.get() + 1);
        if self.bad == 2 && t == 0.5 {
            return [f32::INFINITY, 0.];
        }
        [self.b[0] - self.a[0], self.b[1] - self.a[1]]
    }
    fn intersections(
        &self,
        _other: &Self,
        _tolerance: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        Ok(crate::planar_arrangement::query_fixture_report(
            {
                // 固定fixture仅在原端点连接；不伪装成通用求交器。
                Vec::new()
            },
            self.parameter_range(),
            _other.parameter_range(),
        ))
    }
}
fn line(id: usize, a: [f32; 2], b: [f32; 2], weighted: bool) -> PlanarCurveInput<usize, Segment> {
    PlanarCurveInput {
        source_id: id,
        curve: Segment {
            a,
            b,
            weighted,
            bad: 0,
            points: Rc::new(Cell::new(0)),
            derivatives: Rc::new(Cell::new(0)),
            domains: Rc::new(Cell::new(0)),
        },
    }
}
fn actual_skew(weighted: bool) -> [PlanarCurveInput<usize, Segment>; 2] {
    // 根实际R2诊断：原作者→Plane回投后的bits，不以本测试几何生成预期。
    let a = [1056964609, 1061839555].map(f32::from_bits);
    let b = [1069547520, 1061839555].map(f32::from_bits);
    let c = [1069547522, 1075300882].map(f32::from_bits);
    [line(12, a, b, weighted), line(13, b, c, weighted)]
}
fn retrace(inputs: &[PlanarCurveInput<usize, Segment>], graph: &mut PlanarArrangement<usize>) {
    graph.cycles.clear();
    graph.faces.clear();
    graph.unbounded_cycles.clear();
    graph.diagnostics.clear();
    for edge in &mut graph.half_edges {
        edge.cycle = None;
        edge.face = None;
    }
    super::cycles::trace_cycles(inputs, graph, 1e-10, 1e-5, None);
}

#[test]
fn actual_skew_open_walk_has_exactly_zero_net_boundary_for_both_generic_point_policies() {
    for weighted in [true, false] {
        let inputs = actual_skew(weighted);
        let mut cache =
            PlanarArrangementCache::build([inputs[0].clone()], PlanarArrangementOptions::default());
        cache.update([PlanarCurveChange::Upsert(inputs[1].clone())]);
        let graph = cache.arrangement();
        assert_eq!(graph.nodes.len(), 3);
        assert_eq!(graph.half_edges.len(), 4);
        assert_eq!(graph.open_components, 1);
        assert!(graph.faces.is_empty() && graph.cycles.is_empty());
        let cold = PlanarArrangementCache::build(inputs, PlanarArrangementOptions::default());
        assert_eq!(graph, cold.arrangement());
    }
}

#[test]
fn bridge_twins_do_not_change_real_face_area_in_either_source_direction() {
    for reverse in [true, false] {
        let corners = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        let mut inputs = (0..4)
            .map(|at| {
                let mut pair = [corners[at], corners[(at + 1) % 4]];
                if reverse {
                    pair.reverse();
                }
                line(at, pair[0], pair[1], true)
            })
            .collect::<Vec<_>>();
        let mut bridge = [[1., 1.], [1.5000002, 2.3717084]];
        if reverse {
            bridge.reverse();
        }
        inputs.push(line(4, bridge[0], bridge[1], true));
        let graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
        assert_eq!(graph.faces.len(), 1);
        assert_eq!(graph.faces[0].signed_area, 1.);
        assert!(graph.faces[0].inner_cycles.is_empty());
        assert_eq!(graph.cycles.len(), 2);
        let domains = super::cycle_boundary::input_domains(&inputs);
        let mut marks = vec![usize::MAX; graph.half_edges.len()];
        for (stamp, cycle) in graph.cycles.iter().enumerate() {
            let net = super::cycle_boundary::net_boundary(
                &graph,
                &cycle.half_edge_ids,
                &mut marks,
                stamp,
                &domains,
            )
            .unwrap();
            assert_eq!(net.len(), 4, "只去掉bridge两向，真实闭面四边都保留");
        }
        assert!(
            graph
                .cycles
                .iter()
                .any(|cycle| cycle.half_edge_ids.len() == 6)
        );
    }
}

#[test]
fn reciprocal_index_without_source_parameter_or_vertex_proof_cannot_cancel() {
    let inputs = actual_skew(true);
    let original = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
    let domains = super::cycle_boundary::input_domains(&inputs);
    let walk = [0, 2, 3, 1];
    for case in 0..6 {
        let mut graph = original.clone();
        match case {
            0 => graph.half_edges[0].twin = 0,
            1 => graph.half_edges[1].source_id = 99,
            2 => graph.half_edges[1].parameter_start = 0.5,
            3 => graph.half_edges[0].origin = usize::MAX,
            4 => graph.half_edges[0].parameter_start = f32::NAN,
            _ => {
                graph.half_edges[0].parameter_start = -1.;
                graph.half_edges[1].parameter_end = -1.;
            }
        }
        let mut marks = vec![usize::MAX; graph.half_edges.len()];
        assert!(
            super::cycle_boundary::net_boundary(&graph, &walk, &mut marks, 0, &domains).is_err()
        );
    }
    let mut duplicate = inputs.clone();
    duplicate[1].source_id = duplicate[0].source_id;
    let domains = super::cycle_boundary::input_domains(&duplicate);
    assert!(
        super::cycle_boundary::net_boundary(&original, &walk, &mut [usize::MAX; 4], 0, &domains)
            .is_err()
    );
}

#[test]
fn twin_cancellation_retains_internal_point_and_derivative_finite_contract() {
    for bad in [1, 2] {
        let mut inputs = actual_skew(true);
        let mut graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
        inputs[0].curve.bad = bad;
        assert!(inputs[0].curve.point(0.).into_iter().all(f32::is_finite));
        assert!(inputs[0].curve.point(1.).into_iter().all(f32::is_finite));
        assert!(
            inputs[0]
                .curve
                .derivative(0.)
                .into_iter()
                .all(f32::is_finite)
        );
        assert!(
            inputs[0]
                .curve
                .derivative(1.)
                .into_iter()
                .all(f32::is_finite)
        );
        retrace(&inputs, &mut graph);
        assert!(graph.faces.is_empty() && graph.cycles.is_empty());
        assert!(
            graph
                .diagnostics
                .iter()
                .any(|d| d.code == PlanarDiagnosticCode::UncertifiedInterval
                    && d.message == "曲线环面积无法进行有限数验证")
        );
    }
}

#[test]
fn source_domain_is_borrowed_once_and_original_integral_visits_are_preserved() {
    let inputs = actual_skew(true);
    let mut graph = build_planar_arrangement(&inputs, PlanarArrangementOptions::default());
    for input in &inputs {
        input.curve.points.set(0);
        input.curve.derivatives.set(0);
        input.curve.domains.set(0);
    }
    retrace(&inputs, &mut graph);
    assert_eq!(
        inputs
            .iter()
            .map(|input| input.curve.points.get())
            .sum::<usize>(),
        68
    );
    assert_eq!(
        inputs
            .iter()
            .map(|input| input.curve.derivatives.get())
            .sum::<usize>(),
        68
    );
    assert_eq!(
        inputs
            .iter()
            .map(|input| input.curve.domains.get())
            .sum::<usize>(),
        2
    );
    assert!(graph.cycles.is_empty());
}
