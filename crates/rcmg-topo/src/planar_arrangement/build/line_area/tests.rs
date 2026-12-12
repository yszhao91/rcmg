//! 原r3净旧环作正控；异node/source、缺口、真partial不得凭RN或canonical错误相消。
use super::{measure, source_area};
use crate::planar_arrangement::*;
use rcmg_scalar::{Expansion64 as E, F32RoundError, Interval64 as I};

#[derive(Clone)]
struct Line([[f32; 2]; 2]);
impl PlanarArrangementCurve for Line {
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        if t == 0. {
            self.0[0]
        } else if t == 1. {
            self.0[1]
        } else {
            panic!("来源归约不许从RN内部参数求点")
        }
    }
    fn derivative(&self, _: f32) -> [f32; 2] {
        panic!("精确来源归约不需采样导数")
    }
    fn intersections(
        &self,
        _: &Self,
        _: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        panic!("不重建求交")
    }
}
type Inputs = Vec<PlanarCurveInput<usize, Line>>;
type Graph = PlanarArrangement<usize>;
fn fixture() -> (Inputs, Graph, Vec<usize>, Vec<[I; 2]>) {
    let p = [
        [3212836860, 3204448240],
        [1065353218, 3204448256],
        [1065353218, 1056964616],
        [3212836864, 1056964616],
    ]
    .map(|p| p.map(f32::from_bits));
    let inputs = (0..4)
        .map(|i| PlanarCurveInput {
            source_id: i + 4,
            curve: Line([p[i], p[(i + 1) % 4]]),
        })
        .collect();
    let mut bounds: Vec<_> = p.map(|p| p.map(|v| I::point(f64::from(v)).unwrap())).into();
    // 原area-tie-r2实际new7/new5真点界，非canonical点；端点原Key仍精确scalar。
    for words in [
        [
            [13830554454581050369, 13830554454581050367],
            [9223372036854775810, 2],
        ],
        [
            [4607182419873759231, 4607182419873759233],
            [9223372036854775811, 3],
        ],
    ] {
        bounds.push(words.map(|v| I::new(f64::from_bits(v[0]), f64::from_bits(v[1])).unwrap()));
    }
    let mut graph = Graph::default();
    for i in 0..6 {
        graph.nodes.push(PlanarNode {
            id: format!("actual_port_{i}"),
            point: [f32::NAN; 2],
            outgoing: Vec::new(),
        });
    }
    let one = 1_f32.to_bits();
    let rows = [
        (4, 1, 0, one, 0),
        (7, 0, 4, one, 1056964616),
        (7, 4, 3, 1056964616, 0),
        (6, 3, 2, one, 0),
        (5, 2, 5, one, 1056964600),
        (5, 5, 1, 1056964600, 0),
    ];
    let mut boundary = Vec::new();
    for (source, a, b, s, t) in rows {
        let at = graph.half_edges.len();
        boundary.push(at);
        for (index, origin, target, start, end, twin) in
            [(at, a, b, s, t, at + 1), (at + 1, b, a, t, s, at)]
        {
            graph.half_edges.push(PlanarHalfEdge {
                id: format!("actual_edge_{index}"),
                origin,
                target,
                twin,
                next: None,
                previous: None,
                cycle: None,
                face: None,
                source_id: source,
                parameter_start: f32::from_bits(start),
                parameter_end: f32::from_bits(end),
                tangent: [0.; 2],
            });
            graph.nodes[origin].outgoing.push(index);
        }
    }
    for i in 0..boundary.len() {
        let at = boundary[i];
        let next = boundary[(i + 1) % boundary.len()];
        let previous = boundary[(i + boundary.len() - 1) % boundary.len()];
        graph.half_edges[at].next = Some(next);
        graph.half_edges[at].previous = Some(previous);
        graph.half_edges[at + 1].next = Some(previous + 1);
        graph.half_edges[at + 1].previous = Some(next + 1);
    }
    (inputs, graph, boundary, bounds)
}
fn rejects(inputs: &Inputs, graph: &Graph, boundary: &[usize], bounds: &[[I; 2]]) {
    assert!(matches!(
        source_area(inputs, graph, boundary, bounds),
        Err(F32RoundError::Uncertain)
    ));
}

#[test]
fn real_old_ring_source_fragments_restore_exact_area_and_both_even_reports() {
    let (inputs, graph, boundary, bounds) = fixture();
    let exact = source_area(&inputs, &graph, &boundary, &bounds).unwrap();
    assert_eq!(exact.sub(&E::scalar(-16777221. / 8388608.)).sign(), 0);
    assert_eq!(
        measure(&inputs, &graph, &boundary, &bounds)
            .unwrap()
            .to_bits(),
        3221225474
    );
    let reversed: Vec<_> = boundary
        .iter()
        .rev()
        .map(|at| graph.half_edges[*at].twin)
        .collect();
    assert_eq!(
        source_area(&inputs, &graph, &reversed, &bounds)
            .unwrap()
            .sub(&E::scalar(16777221. / 8388608.))
            .sign(),
        0
    );
    assert_eq!(
        measure(&inputs, &graph, &reversed, &bounds)
            .unwrap()
            .to_bits(),
        1073741826
    );
}

#[test]
fn different_node_same_rn_and_different_source_same_node_do_not_cancel() {
    let (mut inputs, mut graph, boundary, mut bounds) = fixture();
    let source = graph.half_edges[boundary[2]].source_id;
    let original = graph.half_edges[boundary[2]].origin;
    graph.nodes.push(graph.nodes[original].clone());
    bounds.push(bounds[original]);
    graph.half_edges[boundary[2]].origin = graph.nodes.len() - 1;
    rejects(&inputs, &graph, &boundary, &bounds);
    graph.half_edges[boundary[2]].origin = original;
    let curve = inputs
        .iter()
        .find(|r| r.source_id == source)
        .unwrap()
        .curve
        .clone();
    inputs.push(PlanarCurveInput {
        source_id: 8,
        curve,
    });
    graph.half_edges[boundary[2]].source_id = 8;
    rejects(&inputs, &graph, &boundary, &bounds);
}

#[test]
fn missing_piece_and_wrong_native_direction_keep_uncertain() {
    let (inputs, mut graph, boundary, bounds) = fixture();
    let mut missing = boundary.clone();
    missing.remove(2);
    rejects(&inputs, &graph, &missing, &bounds);
    graph.half_edges[boundary[2]].parameter_end = 1.;
    rejects(&inputs, &graph, &boundary, &bounds);
}

#[test]
fn genuine_partial_original_line_is_not_filled_using_rn_or_canonical_points() {
    let (mut inputs, mut graph, boundary, bounds) = fixture();
    let line = &mut inputs
        .iter_mut()
        .find(|r| r.source_id == 7)
        .unwrap()
        .curve
        .0;
    let end64 =
        core::array::from_fn::<_, 2, _>(|i| 2. * f64::from(line[1][i]) - f64::from(line[0][i]));
    line[1] = end64.map(|v| v as f32);
    assert_eq!(line[1].map(f64::from), end64);
    // 原几何D→A仍连续，但它只是新完整D→(2A-D)的[0,1/2]，不可伪作全域。
    for &at in &boundary[1..=2] {
        graph.half_edges[at].parameter_start *= 0.5;
        graph.half_edges[at].parameter_end *= 0.5;
    }
    rejects(&inputs, &graph, &boundary, &bounds);
}
