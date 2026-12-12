//! 完整源可以覆盖合法Partial；未知/坏Partial仍必须拒，不能在筛选中静默隐藏。
use super::super::source_area;
use crate::planar_arrangement::*;
use alloc::{collections::BTreeMap, vec, vec::Vec};
use rcmg_scalar::{F32RoundError, Interval64};

#[derive(Clone)]
struct EndpointCurve([[f32; 2]; 2]);
impl PlanarArrangementCurve for EndpointCurve {
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        match t {
            0. => self.0[0],
            1. => self.0[1],
            _ => panic!("资格核不得求RN内部point"),
        }
    }
    fn derivative(&self, _: f32) -> [f32; 2] {
        panic!("只核原端点")
    }
    fn intersections(
        &self,
        _: &Self,
        _: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        panic!("不新求交")
    }
}
#[test]
fn unknown_or_malformed_partial_is_not_hidden_by_a_complete_alternative() {
    let points: [[f32; 2]; 4] = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let bounds: Vec<_> = points
        .map(|p| p.map(|x| Interval64::point(f64::from(x)).unwrap()))
        .into();
    let mut graph = PlanarArrangement {
        nodes: points
            .into_iter()
            .enumerate()
            .map(|(at, point)| PlanarNode {
                id: format!("n{at}"),
                point,
                outgoing: vec![],
            })
            .collect(),
        ..Default::default()
    };
    let mut inputs = Vec::new();
    for at in 0..4 {
        let source = 10 + at;
        let end = (at + 1) % 4;
        inputs.push(PlanarCurveInput {
            source_id: source,
            curve: EndpointCurve([points[at], points[end]]),
        });
        for (origin, target, a, b, twin) in
            [(at, end, 0., 1., 2 * at + 1), (end, at, 1., 0., 2 * at)]
        {
            graph.half_edges.push(PlanarHalfEdge {
                id: "h".into(),
                origin,
                target,
                twin,
                next: None,
                previous: None,
                cycle: None,
                face: None,
                source_id: source,
                parameter_start: a,
                parameter_end: b,
                tangent: [0.; 2],
            });
        }
    }
    graph.shared_source_spans = BTreeMap::from([(
        0,
        vec![
            PlanarSourceSpan {
                source_id: 10,
                parameter_start: 0.,
                parameter_end: 1.,
            },
            PlanarSourceSpan {
                source_id: 99,
                parameter_start: 1. / 3.,
                parameter_end: 2. / 3.,
            },
        ],
    )]);
    let boundary = [0, 2, 4, 6];
    assert!(
        matches!(
            source_area(&inputs, &graph, &boundary, &bounds),
            Err(F32RoundError::Uncertain)
        ),
        "未知source99不得被覆盖后静默丢弃"
    );
    inputs.push(PlanarCurveInput {
        source_id: 99,
        curve: EndpointCurve([[-1., 0.], [2., 0.]]),
    });
    assert_eq!(
        source_area(&inputs, &graph, &boundary, &bounds)
            .unwrap()
            .sub(&rcmg_scalar::Expansion64::scalar(1.))
            .sign(),
        0
    );
    inputs.last_mut().unwrap().curve.0[0][0] = f32::NAN;
    assert!(
        matches!(
            source_area(&inputs, &graph, &boundary, &bounds),
            Err(F32RoundError::Uncertain)
        ),
        "坏原曲线不得降格为Partial"
    );
    inputs.last_mut().unwrap().curve.0[0][0] = -1.;
    graph.shared_source_spans.get_mut(&0).unwrap()[1].parameter_end = f32::INFINITY;
    assert!(matches!(
        source_area(&inputs, &graph, &boundary, &bounds),
        Err(F32RoundError::Uncertain)
    ));
}
