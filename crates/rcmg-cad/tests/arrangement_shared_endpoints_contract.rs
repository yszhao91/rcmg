//! 同端点的不同轨迹必须保留，真实重合线段仍按原诊断去重。

use rcmg_cad::constraints::ParametricCurve;
use rcmg_core::XYZ;
use rcmg_topo::planar_arrangement::{
    PlanarArrangement, PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput,
    PlanarDiagnosticCode, build_planar_arrangement, validate_planar_arrangement,
};

fn xyz(x: f32, y: f32) -> XYZ<f32> {
    XYZ::new(x, y, 0.0)
}

fn input(id: &str, curve: ParametricCurve) -> PlanarCurveInput<String, ParametricCurve> {
    PlanarCurveInput {
        source_id: id.into(),
        curve,
    }
}

fn options() -> PlanarArrangementOptions {
    PlanarArrangementOptions {
        tolerance: 1.0e-4,
        minimum_parameter_span: 1.0e-7,
        minimum_cycle_area: 1.0e-8,
    }
}

fn assert_two_edge_region(arrangement: &PlanarArrangement<String>) {
    assert_eq!(arrangement.half_edges.len(), 4, "{arrangement:#?}");
    assert_eq!(arrangement.nodes.len(), 2, "{arrangement:#?}");
    assert_eq!(arrangement.open_components, 0, "{arrangement:#?}");
    assert_eq!(arrangement.cycles.len(), 2, "{arrangement:#?}");
    assert_eq!(arrangement.faces.len(), 1, "{arrangement:#?}");
    assert_eq!(arrangement.faces[0].source_ids, ["closing", "geometry_1"]);
    assert!(
        arrangement.diagnostics.iter().all(|diagnostic| !matches!(
            diagnostic.code,
            PlanarDiagnosticCode::CoincidentEdge | PlanarDiagnosticCode::CurveOverlap
        )),
        "{arrangement:#?}"
    );
    assert!(validate_planar_arrangement(arrangement).is_valid());
    for cycle in &arrangement.cycles {
        assert_eq!(cycle.half_edge_ids.len(), 2);
        let first = cycle.half_edge_ids[0];
        let second = cycle.half_edge_ids[1];
        assert_ne!(arrangement.half_edges[first].twin, second);
    }
}

#[test]
fn shared_endpoints_native_nurbs_and_closing_keep_both_sources() {
    // 与原真实 CLI 项目相同的数据，不改 closing、不拆分或引入额外来源。
    let curve = ParametricCurve::BSpline {
        degree: 2,
        control_points: vec![xyz(30.0, 0.0), xyz(31.0, 1.0), xyz(32.0, 0.0)],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        weights: vec![1.0; 3],
        closed: false,
    };
    let closing = ParametricCurve::Line {
        start: xyz(32.0, 0.0),
        end: xyz(30.0, 0.0),
    };
    assert!(curve.is_valid() && closing.is_valid());
    assert_eq!(curve.point(0.5), [31.0, 0.5]);
    assert_eq!(closing.point(0.5), [31.0, 0.0]);
    assert!(!curve.overlaps(&closing, options().tolerance));
    let inputs = [input("geometry_1", curve), input("closing", closing)];
    let arrangement = build_planar_arrangement(&inputs, options());
    assert_two_edge_region(&arrangement);
    // 这里只锁拓扑面积非退化；精确面积 2/3 与原数值导数积分债另行记录。
    assert!(arrangement.faces[0].signed_area > 0.5);
}

#[test]
fn shared_endpoints_same_curve_variant_distinct_graphs_are_not_duplicates() {
    let inputs = [
        input(
            "geometry_1",
            ParametricCurve::Bezier {
                control_points: vec![xyz(30.0, 0.0), xyz(31.0, 1.0), xyz(32.0, 0.0)],
            },
        ),
        input(
            "closing",
            ParametricCurve::Bezier {
                control_points: vec![xyz(32.0, 0.0), xyz(31.0, -1.0), xyz(30.0, 0.0)],
            },
        ),
    ];
    let arrangement = build_planar_arrangement(&inputs, options());
    assert_two_edge_region(&arrangement);
    assert!((arrangement.faces[0].signed_area - 4.0 / 3.0).abs() < 1.0e-3);
}

#[test]
fn shared_endpoints_true_duplicate_lines_keep_original_rejection() {
    for reversed in [false, true] {
        let a = xyz(30.0, 0.0);
        let b = xyz(32.0, 0.0);
        let first = ParametricCurve::Line { start: a, end: b };
        let second = if reversed {
            ParametricCurve::Line { start: b, end: a }
        } else {
            first.clone()
        };
        assert!(first.overlaps(&second, options().tolerance));
        let arrangement = build_planar_arrangement(
            &[input("geometry_1", first), input("closing", second)],
            options(),
        );
        assert_eq!(arrangement.half_edges.len(), 2, "{arrangement:#?}");
        assert!(arrangement.faces.is_empty(), "{arrangement:#?}");
        assert!(
            arrangement
                .diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == PlanarDiagnosticCode::CurveOverlap })
        );
        assert!(
            arrangement
                .diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == PlanarDiagnosticCode::CoincidentEdge })
        );
        assert!(validate_planar_arrangement(&arrangement).is_valid());
    }
}

// 此正文追加到原 Before3 单叶之后；原三测试与辅助函数保持全文前缀。

#[test]
fn shared_endpoints_duplicate_lines_preserve_split_interval_rejection() {
    let first = ParametricCurve::Line {
        start: xyz(30.0, 0.0),
        end: xyz(34.0, 0.0),
    };
    let reverse = ParametricCurve::Line {
        start: xyz(34.0, 0.0),
        end: xyz(30.0, 0.0),
    };
    let crossing = ParametricCurve::Line {
        start: xyz(32.0, -1.0),
        end: xyz(32.0, 1.0),
    };
    let arrangement = build_planar_arrangement(
        &[
            input("first", first),
            input("reverse", reverse),
            input("crossing", crossing),
        ],
        options(),
    );
    assert_eq!(arrangement.nodes.len(), 5, "{arrangement:#?}");
    assert_eq!(arrangement.half_edges.len(), 8, "{arrangement:#?}");
    assert!(arrangement.faces.is_empty(), "{arrangement:#?}");
    assert_eq!(
        arrangement
            .diagnostics
            .iter()
            .filter(|diagnostic| { diagnostic.code == PlanarDiagnosticCode::CoincidentEdge })
            .count(),
        2,
        "{arrangement:#?}"
    );
    assert!(
        arrangement
            .half_edges
            .iter()
            .all(|edge| edge.source_id != "reverse")
    );
    assert!(validate_planar_arrangement(&arrangement).is_valid());
}

#[test]
fn shared_endpoints_cached_and_full_build_keep_same_lens_semantics() {
    use rcmg_topo::planar_arrangement::{PlanarArrangementCache, PlanarCurveChange};

    let curve = ParametricCurve::BSpline {
        degree: 2,
        control_points: vec![xyz(30.0, 0.0), xyz(31.0, 1.0), xyz(32.0, 0.0)],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        weights: vec![1.0; 3],
        closed: false,
    };
    let closing = ParametricCurve::Line {
        start: xyz(32.0, 0.0),
        end: xyz(30.0, 0.0),
    };
    let inputs = [input("geometry_1", curve), input("closing", closing)];
    let full = build_planar_arrangement(&inputs, options());
    assert_two_edge_region(&full);
    let reversed = build_planar_arrangement(&[inputs[1].clone(), inputs[0].clone()], options());
    assert_two_edge_region(&reversed);
    let mut cache = PlanarArrangementCache::build(inputs.clone(), options());
    assert_two_edge_region(cache.arrangement());
    cache.update([PlanarCurveChange::Remove("closing".to_string())]);
    assert_eq!(cache.arrangement().half_edges.len(), 2);
    cache.update([PlanarCurveChange::Upsert(inputs[1].clone())]);
    assert_two_edge_region(cache.arrangement());
    assert_eq!(full.faces[0].id, reversed.faces[0].id);
    assert_eq!(full.faces[0].id, cache.arrangement().faces[0].id);
}
