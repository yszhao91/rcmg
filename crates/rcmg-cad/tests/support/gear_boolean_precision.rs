//! 同一米制原生齿形的测试输入与排列适配，不实现第二套生产算法。
use super::*;
use rcmg_curve::NurbsCurve;

pub(super) fn tooth_edges(
    specification: SpurGearSpecification<f32>,
    radius: f32,
) -> Vec<ExactProfileEdge> {
    let flanks = specification.tooth_flanks(2).unwrap();
    let p = |v: [f32; 2]| XYZ::new(v[0], v[1], 0.0);
    let a = p(flanks.clockwise[0].control_points[0]);
    let b = p(flanks.clockwise.last().unwrap().control_points[3]);
    let c = p(flanks.counter_clockwise[0].control_points[0]);
    let d = p(flanks.counter_clockwise.last().unwrap().control_points[3]);
    let radial = |v: XYZ<f32>| {
        let length = v.x.hypot(v.y);
        XYZ::new(v.x * radius / length, v.y * radius / length, 0.0)
    };
    let (ra, rc) = (radial(a), radial(c));
    let mut edges = vec![line(ra, a)];
    for segment in flanks.clockwise {
        edges.push(bezier(segment.control_points));
    }
    let (u, v) = (b.normalize(), d.normalize());
    edges.push(arc(b, d, u.cross(v).z.atan2(u.dot(v))));
    for segment in flanks.counter_clockwise.into_iter().rev() {
        let mut points = segment.control_points;
        points.reverse();
        edges.push(bezier(points));
    }
    edges.push(line(c, rc));
    let (u, v) = (rc.normalize(), ra.normalize());
    edges.push(arc(rc, ra, u.cross(v).z.atan2(u.dot(v))));
    for (i, edge) in edges.iter_mut().enumerate() {
        edge.source_name = format!("edge-{i}");
    }
    edges
}

pub(super) fn prepare_tooth(supports: Vec<ExactProfileEdge>) -> Vec<ExactProfileEdge> {
    use rcmg_cad::constraints::ParametricCurve;
    use rcmg_topo::planar_arrangement::{
        PlanarArrangementOptions, PlanarCurveInput, build_planar_arrangement,
    };
    // 消费与产品相同的原参数曲线排列；不能用手拼完整边替代真实分割/方向结果。
    let inputs = supports
        .iter()
        .enumerate()
        .map(|(i, e)| PlanarCurveInput {
            source_id: i,
            curve: match &e.curve {
                CurveGeometry::Line { start, end } => ParametricCurve::Line {
                    start: *start,
                    end: *end,
                },
                CurveGeometry::Nurbs(curve) => ParametricCurve::Bezier {
                    control_points: curve.control_points().to_vec(),
                },
                CurveGeometry::CircularArc { .. } => ParametricCurve::CircularArc {
                    center: XYZ::ZERO,
                    start: e.start,
                    end: e.end,
                    normal: XYZ::Z,
                    clockwise: e.parameter_range.1 < 0.0,
                },
                _ => unreachable!(),
            },
        })
        .collect::<Vec<_>>();
    let graph = build_planar_arrangement(
        &inputs,
        PlanarArrangementOptions {
            tolerance: 1e-4,
            minimum_parameter_span: 1e-7,
            minimum_cycle_area: 1e-8,
        },
    );
    assert_eq!(graph.faces.len(), 1);
    assert_eq!(graph.open_components, 0);
    let cycle = &graph.cycles[graph.faces[0].outer_cycle];
    assert!(cycle.signed_area > 0.0);
    let mut edges = cycle
        .half_edge_ids
        .iter()
        .map(|id| {
            let half = &graph.half_edges[*id];
            let mut edge = supports[half.source_id].clone();
            edge.start = inputs[half.source_id].curve.point_at(half.parameter_start);
            edge.end = inputs[half.source_id].curve.point_at(half.parameter_end);
            let scale = if matches!(edge.curve, CurveGeometry::CircularArc { .. }) {
                edge.parameter_range.1
            } else {
                1.0
            };
            edge.parameter_range = (half.parameter_start * scale, half.parameter_end * scale);
            edge
        })
        .collect::<Vec<_>>();
    for i in 0..edges.len() {
        let next = edges[(i + 1) % edges.len()].start;
        assert!((edges[i].end - next).length() <= 1e-4);
        edges[i].end = next;
    }
    edges
}

fn line(start: XYZ<f32>, end: XYZ<f32>) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name: "line".into(),
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0.0, 1.0),
    }
}

fn bezier(points: [[f32; 2]; 4]) -> ExactProfileEdge {
    let points = points.map(|p| XYZ::new(p[0], p[1], 0.0));
    ExactProfileEdge {
        source_name: "bezier".into(),
        start: points[0],
        end: points[3],
        curve: CurveGeometry::Nurbs(NurbsCurve::new(
            points.into(),
            vec![1.0; 4],
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            3,
        )),
        parameter_range: (0.0, 1.0),
    }
}

pub(super) fn arc(start: XYZ<f32>, end: XYZ<f32>, span: f32) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name: "arc".into(),
        start,
        end,
        curve: CurveGeometry::CircularArc {
            center: XYZ::ZERO,
            normal: XYZ::Z,
            reference_direction: start.normalize(),
            radius: start.length(),
            start_angle: 0.0,
            end_angle: span,
        },
        parameter_range: (0.0, span),
    }
}

pub(super) fn extrude(edges: Vec<ExactProfileEdge>) -> BRepTopology {
    let region = ExactProfileRegion {
        source_name: "region".into(),
        outer: ExactProfileLoop {
            source_name: "outer".into(),
            edges,
        },
        holes: vec![],
    };
    extrude_exact_regions(
        &[region],
        XYZ::ZERO,
        XYZ::X,
        XYZ::Y,
        XYZ::Z * 12.0,
        // 与宿主PROFILE_HEAL_TOLERANCE相同；布尔仍严格使用上方1e-5 m原预算。
        1e-4,
    )
    .unwrap()
    .topology
}
