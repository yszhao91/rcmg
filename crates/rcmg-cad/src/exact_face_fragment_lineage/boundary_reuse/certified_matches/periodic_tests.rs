//! 完整周期的原生双端口与真实歧义；不把同世界接缝焊成单参数。
use super::endpoint::snap_to_graph_endpoint;
use super::{CertifiedBoundaryReuse, normalize_certified_matches};
use crate::{
    ExactCircle3, ExactIntersectionCurve3, ExactIntersectionEdge, ExactIntersectionGraph,
    ExactLine, FaceFragmentLineageError, IntersectionFaceRef, IntersectionOperand,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

fn edge(curve: ExactIntersectionCurve3, range: (f32, f32)) -> ExactIntersectionEdge {
    let mut graph = ExactIntersectionGraph::new(1e-5).unwrap();
    let face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    };
    let other = IntersectionFaceRef {
        operand: IntersectionOperand::Tool(0),
        face_id: FaceId(0),
    };
    let id = graph
        .add_segment(curve, range, face, other, "periodic-native-ports".into())
        .unwrap();
    graph.edges[id.0].clone()
}

fn circle(range: (f32, f32)) -> ExactIntersectionEdge {
    edge(
        ExactIntersectionCurve3::Circle(ExactCircle3 {
            center: XYZ::ZERO,
            normal: XYZ::new(0., 0., 1.),
            radius: 2.,
        }),
        range,
    )
}

fn record(
    t: &mut BRepTopology,
    e: &ExactIntersectionEdge,
    range: (f32, f32),
) -> CertifiedBoundaryReuse {
    let a = t.add_vertex(e.curve.evaluate(range.0));
    let b = t.add_vertex(e.curve.evaluate(range.1));
    let (curve, _) =
        crate::exact_intersection_curve_brep::brep_curve(&e.curve, (0., core::f32::consts::TAU))
            .unwrap();
    let id = t.add_edge(a, b, curve, range);
    CertifiedBoundaryReuse::new_from_graph_ordered_brep_parameters(
        e,
        range,
        id,
        range,
        range,
        e.first_face,
        FaceId(0),
    )
}

#[test]
fn periodic_start_and_end_keep_distinct_native_ports_in_both_directions() {
    let end = core::f32::consts::TAU;
    for range in [(0., end), (end, 0.)] {
        let e = circle(range);
        assert_eq!(e.start, e.end, "原图确认这是同Vertex的完整周期");
        for parameter in [0., end, end.next_down()] {
            assert_eq!(
                snap_to_graph_endpoint(&e, parameter, 1e-5).to_bits(),
                parameter.to_bits()
            );
        }
    }
    let e = edge(
        ExactIntersectionCurve3::Line(ExactLine {
            origin: XYZ::ZERO,
            direction: XYZ::new(1., 0., 0.),
        }),
        (0., 1.),
    );
    assert_eq!(snap_to_graph_endpoint(&e, 1. - 1e-6, 1e-5), 1.);
    assert_eq!(snap_to_graph_endpoint(&e, 1e-6, 1e-5), 0.);
}

#[test]
fn four_certified_circle_quarters_do_not_overlap_when_the_last_reaches_the_seam() {
    let q = core::f32::consts::FRAC_PI_2;
    let ports = [0., q, core::f32::consts::PI, 3. * q, core::f32::consts::TAU];
    for reverse in [false, true] {
        let e = circle(if reverse {
            (ports[4], 0.)
        } else {
            (0., ports[4])
        });
        let mut t = BRepTopology::new();
        let mut matches = Vec::new();
        for pair in ports.windows(2) {
            let range = if reverse {
                (pair[1], pair[0])
            } else {
                (pair[0], pair[1])
            };
            matches.push(record(&mut t, &e, range));
        }
        let expected = matches.clone();
        let actual = normalize_certified_matches(&t, &e, matches, 1e-5).unwrap();
        assert_eq!(actual, expected, "每个原双域映射和方向必须原样保留");
    }
}

#[test]
fn genuinely_overlapping_different_boundary_edges_are_still_ambiguous() {
    let e = circle((0., core::f32::consts::TAU));
    let mut t = BRepTopology::new();
    let a = record(&mut t, &e, (0., core::f32::consts::FRAC_PI_2));
    let b = record(&mut t, &e, (0., core::f32::consts::FRAC_PI_2));
    assert_ne!(a.brep_edge, b.brep_edge);
    assert!(matches!(
        normalize_certified_matches(&t, &e, vec![a, b], 1e-5),
        Err(FaceFragmentLineageError::AmbiguousBoundaryReuseDetailed { .. })
    ));
}
