//! 唯一RN及严格非零符号门不访问来源oracle，保原真微面165。
use super::super::super::types::{PlanarHalfEdge, PlanarNode};
use super::*;
use alloc::vec;

#[derive(Clone)]
struct UnusedCurve;
impl PlanarArrangementCurve for UnusedCurve {
    fn parameter_range(&self) -> (f32, f32) {
        panic!("不应访问oracle")
    }
    fn point(&self, _: f32) -> [f32; 2] {
        panic!("不应访问oracle")
    }
    fn derivative(&self, _: f32) -> [f32; 2] {
        panic!("不应访问oracle")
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

fn triangle_graph(reverse: bool) -> PlanarArrangement<usize> {
    PlanarArrangement {
        nodes: (0..3)
            .map(|_| PlanarNode {
                id: "unused-storage-coordinate".into(),
                point: [f32::NAN; 2],
                outgoing: Vec::new(),
            })
            .collect(),
        half_edges: (0..3)
            .map(|at| {
                let mut ends = [at, (at + 1) % 3];
                if reverse {
                    ends.reverse();
                }
                PlanarHalfEdge {
                    id: "original-private-area-gate".into(),
                    origin: ends[0],
                    target: ends[1],
                    twin: at,
                    next: None,
                    previous: None,
                    cycle: None,
                    face: None,
                    source_id: at,
                    parameter_start: 0.,
                    parameter_end: 1.,
                    tangent: [0.; 2],
                }
            })
            .collect(),
        ..Default::default()
    }
}

fn exact_point(point: [f64; 2]) -> [Interval64; 2] {
    point.map(|x| Interval64::point(x).unwrap())
}

#[test]
fn original_true_micro_165_unique_round_path_never_uses_source_or_canonical() {
    // 原Fraction最窄界；非原App GPU验收。空来源+panic策略专门证明lazy fastpath。
    let bounds = [
        exact_point([-4.172325134277344e-7, -3.2782554626464844e-7]),
        [
            Interval64::new(2.3841795382678748e-7, 2.384179538267875e-7).unwrap(),
            Interval64::point(0.).unwrap(),
        ],
        [
            Interval64::new(-1.0728832933184511e-6, -1.072883293318451e-6).unwrap(),
            Interval64::point(0.).unwrap(),
        ],
    ];
    let inputs: Vec<PlanarCurveInput<usize, UnusedCurve>> = vec![];
    for reverse in [false, true] {
        let graph = triangle_graph(reverse);
        let before = graph.half_edges.clone();
        let bits = 712114165 | if reverse { 0x80000000 } else { 0 };
        assert_eq!(
            measure(&inputs, &graph, &[0, 1, 2], &bounds)
                .unwrap()
                .to_bits(),
            bits
        );
        assert_eq!(graph.half_edges, before);
    }
}

#[test]
fn strict_interval_sign_and_nonzero_f32_requirement_remain_unchanged() {
    let ambiguous = [
        exact_point([-1., 0.]),
        exact_point([1., 0.]),
        [
            Interval64::point(0.).unwrap(),
            Interval64::new(-1., 1.).unwrap(),
        ],
    ];
    let s = 2_f64.powi(-100);
    let tiny = [
        exact_point([0., 0.]),
        exact_point([s, 0.]),
        exact_point([0., s]),
    ];
    let inputs: Vec<PlanarCurveInput<usize, UnusedCurve>> = vec![];
    for bounds in [ambiguous, tiny] {
        assert!(measure(&inputs, &triangle_graph(false), &[0, 1, 2], &bounds).is_err());
    }
}
