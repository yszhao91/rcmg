//! 同一空间端点资格同时驱动原切分计划与原残差传播，不用参数长度猜距离。
use super::*;
use crate::{
    ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine, IntersectionFaceRef,
    IntersectionOperand, MaterializedIntersectionEdge,
};
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, FaceId};

#[path = "endpoint_contract_tests/graph_floor_tests.rs"]
mod graph_floor_tests;

fn fixture(length: f32, range: (f32, f32)) -> BRepTopology {
    let mut topology = BRepTopology::new();
    let delta = length / (range.1 - range.0);
    let curve = CurveGeometry::Line {
        start: XYZ::new(-range.0 * delta, 0., 0.),
        end: XYZ::new((1. - range.0) * delta, 0., 0.),
    };
    let a = topology.add_vertex(rcmg_topo::evaluate_curve(&curve, range.0));
    let b = topology.add_vertex(rcmg_topo::evaluate_curve(&curve, range.1));
    topology.add_edge(a, b, curve, range);
    topology
}

fn record(
    topology: &BRepTopology,
    range: (f32, f32),
    offset_y: f32,
) -> (ExactIntersectionGraph, MaterializedIntersectionEdge) {
    let target = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    };
    let curve = &topology.edges[0].curve;
    let offset = XYZ::new(0., offset_y, 0.);
    let a = rcmg_topo::evaluate_curve(curve, range.0) + offset;
    let b = rcmg_topo::evaluate_curve(curve, range.1) + offset;
    // 短边夹具的真实段小于1e-6；图准入容差须小于该段，不改变被测操作容差。
    let mut graph = ExactIntersectionGraph::new(2f32.powi(-40)).unwrap();
    let id = graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: a,
                direction: b - a,
            }),
            (0., 1.),
            target,
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: FaceId(0),
            },
            "端点合同的实际图边".into(),
        )
        .unwrap_or_else(|error| {
            panic!(
                "图夹具拒绝：{error:?}，起点={a:?}，终点={b:?}，图容差={}",
                graph.tolerance
            )
        });
    let mapping = MaterializedIntersectionEdge::new(
        &graph.edges[id.0],
        (0., 1.),
        EdgeId(0),
        range,
        false,
        target,
        FaceId(0),
    );
    (graph, mapping)
}

#[test]
fn actual_record_parameter_reuses_boundary_without_conflicting_parameter_ulp_rule() {
    let mut topology = fixture(1., (0., 1.));
    let before = topology.clone();
    // 根实际失败记录的原生参数；空间距小于1e-5，旧16ULP判据却拒绝首项。
    let range = (2.4795531e-6, 0.9999998);
    assert!(range.0 > 16. * f32::EPSILON);
    let (graph, mapping) = record(&topology, range, 0.);
    assert!(
        collect(&topology, core::slice::from_ref(&mapping), 1e-5)
            .unwrap()
            .is_empty()
    );
    super::super::commit_reuse_topology_transaction(
        &mut topology,
        &graph,
        &mut [mapping],
        &mut [],
        1e-5,
    )
    .unwrap();
    // 有限夹具按派生Debug比较全部字段，不为测试改变生产拓扑的trait合同。
    assert_eq!(
        alloc::format!("{:?}", topology.edges),
        alloc::format!("{:?}", before.edges)
    );
    assert_eq!(topology.vertices.len(), before.vertices.len());
    assert!(topology.vertices[0].tolerance >= range.0);
    assert!(topology.vertices[0].tolerance < 1e-5);
}

#[test]
fn dyadic_native_scales_lengths_and_both_near_end_sides_share_one_contract() {
    for length in [2f32.powi(-24), 1., 2f32.powi(20)] {
        for range in [(0., 1.), (2., 4.), (-4., -2.)] {
            let topology = fixture(length, range);
            let edge = &topology.edges[0];
            let tolerance = length * 2f32.powi(-12);
            let shift = (range.1 - range.0) * 2f32.powi(-16);
            for parameter in [range.0 - shift, range.0 + shift] {
                assert_eq!(
                    parameter_endpoint(edge, parameter, tolerance),
                    Ok(Some(edge.start_vertex))
                );
            }
            for parameter in [range.1 - shift, range.1 + shift] {
                assert_eq!(
                    parameter_endpoint(edge, parameter, tolerance),
                    Ok(Some(edge.end_vertex))
                );
            }
            assert_eq!(
                parameter_endpoint(edge, (range.0 + range.1) * 0.5, tolerance),
                Ok(None)
            );
        }
    }
}

#[test]
fn beyond_spatial_tolerance_retains_real_interior_split_on_short_and_long_edges() {
    for length in [2f32.powi(-10), 1., 2f32.powi(20)] {
        let topology = fixture(length, (0., 1.));
        let (graph, mapping) = record(&topology, (0.25, 0.75), 0.);
        let tolerance = length * 2f32.powi(-12);
        let plans = collect(&topology, core::slice::from_ref(&mapping), tolerance).unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].0, EdgeId(0));
        assert_eq!(
            plans[0].1.iter().map(|p| p.parameter).collect::<Vec<_>>(),
            vec![0.25, 0.75]
        );
        // 尚未切出的内部点不能被端点传播冒认；原不可变计划没有改作者。
        let mut candidate = topology.clone();
        assert!(
            super::super::endpoint_tolerance::propagate_reused_endpoint_tolerances(
                &mut candidate,
                &graph,
                &[mapping],
                tolerance,
            )
            .is_err()
        );
        assert_eq!(
            alloc::format!("{candidate:?}"),
            alloc::format!("{topology:?}")
        );
    }
}

#[test]
fn conservative_threshold_boundary_and_nonfinite_inputs_are_not_silent_endpoints() {
    let topology = fixture(1., (0., 1.));
    let edge = &topology.edges[0];
    let tolerance = 2f32.powi(-15);
    assert_eq!(
        parameter_endpoint(edge, tolerance.next_down(), tolerance),
        Ok(Some(edge.start_vertex))
    );
    assert_eq!(
        parameter_endpoint(edge, tolerance.next_up(), tolerance),
        Ok(None)
    );
    assert!(
        parameter_endpoint(edge, tolerance, tolerance).is_err(),
        "阈值相交区间保守未知"
    );
    for parameter in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.5, 1.5] {
        assert!(parameter_endpoint(edge, parameter, tolerance).is_err());
    }
    for limit in [f32::NAN, f32::INFINITY, -1.] {
        assert!(parameter_endpoint(edge, 0., limit).is_err());
    }
    let mut invalid = topology.clone();
    invalid.edges[0].curve = CurveGeometry::Line {
        start: XYZ::new(f32::INFINITY, 0., 0.),
        end: XYZ::new(1., 0., 0.),
    };
    assert!(parameter_endpoint(&invalid.edges[0], 0.5, tolerance).is_err());
}

#[test]
fn spatial_endpoint_classification_keeps_original_graph_to_vertex_budget_and_atomicity() {
    let mut topology = fixture(1., (0., 1.));
    let before = topology.clone();
    let (graph, mapping) = record(&topology, (2.4795531e-6, 0.9999998), 1e-3);
    let mut records = [mapping];
    let before_records = records.clone();
    assert!(collect(&topology, &records, 1e-5).unwrap().is_empty());
    let error = super::super::commit_reuse_topology_transaction(
        &mut topology,
        &graph,
        &mut records,
        &mut [],
        1e-5,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        FaceFragmentLineageError::BoundaryReuseResidual { .. }
    ));
    assert_eq!(alloc::format!("{topology:?}"), alloc::format!("{before:?}"));
    assert_eq!(records, before_records);
}

#[test]
fn two_distinct_near_endpoints_are_ambiguous_except_at_exact_native_boundary() {
    let topology = fixture(2f32.powi(-24), (0., 1.));
    let edge = &topology.edges[0];
    let tolerance = 2f32.powi(-20);
    assert_eq!(
        parameter_endpoint(edge, 0., tolerance),
        Ok(Some(edge.start_vertex))
    );
    assert_eq!(
        parameter_endpoint(edge, 1., tolerance),
        Ok(Some(edge.end_vertex))
    );
    assert!(parameter_endpoint(edge, 0.25, tolerance).is_err());
    assert!(parameter_endpoint(edge, 0.75, tolerance).is_err());
    // 参数比旧16ULP窗口还小，不意味着长边上的空间点靠近端点。
    let long = fixture(2f32.powi(20), (0., 1.));
    assert_eq!(
        parameter_endpoint(&long.edges[0], f32::EPSILON, 1e-5),
        Ok(None)
    );
    assert!(parameter_endpoint(&long.edges[0], -f32::EPSILON, 1e-5).is_err());
}

#[test]
fn periodic_spatial_return_is_not_a_native_endpoint_or_an_outside_domain_permission() {
    let mut topology = fixture(1., (0., 1.));
    // 原Line端点不能用来推论一般曲线；圆绕回同一坐标仍须原生近端资格。
    let edge = &mut topology.edges[0];
    edge.curve = CurveGeometry::Arc {
        center: XYZ::new(0., 0., 0.),
        radius: 1.,
        start_angle: 0.,
        end_angle: core::f32::consts::TAU * 2.,
    };
    edge.parameter_range = (0., core::f32::consts::TAU * 2.);
    assert!(parameter_endpoint(edge, core::f32::consts::TAU, 1e-4).is_err());
    assert!(parameter_endpoint(edge, core::f32::consts::TAU * 3., 1e-4).is_err());
    assert_eq!(
        parameter_endpoint(edge, 0., 1e-4),
        Ok(Some(edge.start_vertex))
    );
    assert_eq!(
        parameter_endpoint(edge, edge.parameter_range.1, 1e-4),
        Ok(Some(edge.end_vertex))
    );
}

#[test]
fn one_within_one_uncertain_is_not_a_unique_endpoint_in_either_direction() {
    // 精确解析：support0→2，native[0,.75]，两顶点位于0与1.5。
    let topology = fixture(1.5, (0., 0.75));
    let edge = &topology.edges[0];
    assert!(parameter_endpoint(edge, 0.25, 1.).is_err()); // 点.5，距离.5/1
    assert!(parameter_endpoint(edge, 0.5, 1.).is_err()); // 点1，距离1/.5
    assert_eq!(
        parameter_endpoint(edge, 0.25, 0.75),
        Ok(Some(edge.start_vertex))
    );
    assert_eq!(
        parameter_endpoint(edge, 0.5, 0.75),
        Ok(Some(edge.end_vertex))
    );
    assert_eq!(
        parameter_endpoint(edge, 0., 1.5),
        Ok(Some(edge.start_vertex))
    );
    assert_eq!(
        parameter_endpoint(edge, 0.75, 1.5),
        Ok(Some(edge.end_vertex))
    );
}
