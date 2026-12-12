//! 原生Bezier→原求交适配→唯一DCEL的闭叶合同；不手工注入self hits。

use rcmg_curve::ParametricCurve;

use rcmg_core::XYZ;
use rcmg_topo::planar_arrangement::{
    PlanarArrangement, PlanarArrangementCache, PlanarArrangementCurve, PlanarArrangementOptions,
    PlanarCurveChange, PlanarCurveInput, PlanarDiagnosticCode, build_planar_arrangement,
    validate_planar_arrangement,
};

fn xyz(x: f32, y: f32) -> XYZ<f32> {
    XYZ::new(x, y, 0.0)
}
fn input(curve: ParametricCurve) -> PlanarCurveInput<&'static str, ParametricCurve> {
    PlanarCurveInput {
        source_id: "native",
        curve,
    }
}
fn options() -> PlanarArrangementOptions {
    PlanarArrangementOptions {
        tolerance: 1.0e-5,
        ..Default::default()
    }
}
fn closed(reverse: bool) -> ParametricCurve {
    // t=2u-1：x=t²-1,y=t(t²-1)，u∈[0,1]，端点相同但面积8/15。
    let mut control_points = vec![
        xyz(0.0, 0.0),
        xyz(-4.0 / 3.0, 4.0 / 3.0),
        xyz(-4.0 / 3.0, -4.0 / 3.0),
        xyz(0.0, 0.0),
    ];
    if reverse {
        control_points.reverse();
    }
    ParametricCurve::Bezier { control_points }
}
// 此护栏只检测拓扑修复的面积数量级回归，不是一般曲线的误差认证。
// 原16步Simpson未变，下面单独用解析偏差暴露它未达1e-5面积精度。
fn assert_legacy_area_regression(result: &PlanarArrangement<&str>, area: f64) {
    assert!(
        validate_planar_arrangement(result).is_valid(),
        "{result:#?}"
    );
    let total: f64 = result.faces.iter().map(|f| f64::from(f.signed_area)).sum();
    assert!(
        (total - area).abs() < 1.0e-4,
        "{total} != independent {area}"
    );
    assert!(
        !result
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::ZeroLengthEdge)
    );
}

#[test]
fn native_bezier_single_edge_leaf_keeps_exact_source_interval_and_eight_fifteenths_both_directions()
{
    for reverse in [false, true] {
        let curve = closed(reverse);
        assert!(curve.is_valid());
        assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 1.0e-5), None);
        let result = build_planar_arrangement(&[input(curve)], options());
        assert_eq!(result.faces.len(), 1);
        assert_eq!(result.nodes.len(), 1);
        assert_eq!(result.half_edges.len(), 2);
        assert_legacy_area_regression(&result, 8.0 / 15.0);
        assert!(result.half_edges.iter().all(|e| {
            e.source_id == "native"
                && e.parameter_start.min(e.parameter_end) == 0.0
                && e.parameter_start.max(e.parameter_end) == 1.0
        }));
        assert_eq!(
            result.cycles[result.faces[0].outer_cycle]
                .half_edge_ids
                .len(),
            1
        );
    }
}

#[test]
fn actual_native_cubic_self_intersection_preserves_inner_leaf_with_open_branches() {
    // t=4u-2的原生三次Bezier；独立交点u=1/4、3/4，不由测试注入graph。
    let curve = ParametricCurve::Bezier {
        control_points: vec![
            xyz(3.0, -6.0),
            xyz(-7.0 / 3.0, 26.0 / 3.0),
            xyz(-7.0 / 3.0, -26.0 / 3.0),
            xyz(3.0, 6.0),
        ],
    };
    let hits = curve.self_intersections(1.0e-5).unwrap().intersections;
    assert!(
        hits.iter()
            .any(|h| (h.t1 - 0.25).abs() < 1.0e-4 && (h.t2.unwrap() - 0.75).abs() < 1.0e-4),
        "{hits:?}"
    );
    let result = build_planar_arrangement(&[input(curve)], options());
    assert_eq!(result.faces.len(), 1);
    assert!(
        result.faces[0].inner_cycles.is_empty(),
        "回走开放枝不能伪造孔洞"
    );
    assert!(result.open_components > 0, "闭叶外的两支开放曲线不能被裁掉");
    assert_legacy_area_regression(&result, 8.0 / 15.0);
    assert!(
        result
            .half_edges
            .iter()
            .any(|e| e.parameter_start.min(e.parameter_end) < 0.01)
    );
    assert!(
        result
            .half_edges
            .iter()
            .any(|e| e.parameter_start.max(e.parameter_end) > 0.99)
    );
}

#[test]
fn native_cold_incremental_remove_restore_and_reverse_keep_same_closed_leaf() {
    let mut cache = PlanarArrangementCache::build([input(closed(false))], options());
    for reverse in [false, true, false] {
        cache.update([PlanarCurveChange::Upsert(input(closed(reverse)))]);
        let cold = PlanarArrangementCache::build([input(closed(reverse))], options());
        assert_eq!(cache.arrangement(), cold.arrangement());
        assert_legacy_area_regression(cache.arrangement(), 8.0 / 15.0);
        cache.update([PlanarCurveChange::Remove("native")]);
        assert!(cache.arrangement().half_edges.is_empty());
        cache.update([PlanarCurveChange::Upsert(input(closed(reverse)))]);
        assert_eq!(cache.arrangement(), cold.arrangement());
    }
}

#[test]
fn native_line_certifies_only_valid_intervals_and_exact_tolerance_boundary() {
    let constant = ParametricCurve::Line {
        start: xyz(2.0, 3.0),
        end: xyz(2.0, 3.0),
    };
    assert_eq!(
        constant.interval_is_degenerate((0.0, 1.0), 1.0e-5),
        Some(true)
    );
    let result = build_planar_arrangement(&[input(constant)], options());
    assert!(result.half_edges.is_empty());
    assert!(
        result
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::ZeroLengthEdge)
    );
    assert!(
        result
            .diagnostics
            .iter()
            .any(|d| d.intersection_query.is_some())
    );
    let tol = 0.25_f32;
    for (length, expected) in [(tol, Some(true)), (tol.next_up(), Some(false))] {
        let line = ParametricCurve::Line {
            start: xyz(0.0, 0.0),
            end: xyz(length, 0.0),
        };
        assert_eq!(line.interval_is_degenerate((0.0, 1.0), tol), expected);
        assert_eq!(line.interval_is_degenerate((1.0, 0.0), tol), expected);
        for range in [
            (f32::NAN, 1.0),
            (0.0, f32::INFINITY),
            (-1.0, 1.0),
            (0.5, 0.5),
        ] {
            assert_eq!(line.interval_is_degenerate(range, tol), None);
        }
        for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(line.interval_is_degenerate((0.0, 1.0), invalid), None);
        }
    }
    let constant_bezier = ParametricCurve::Bezier {
        control_points: vec![xyz(3.0, 4.0); 4],
    };
    assert_eq!(
        constant_bezier.interval_is_degenerate((0.25, 0.75), 1.0e-5),
        Some(true)
    );
}

#[test]
fn native_quarter_alias_is_not_certified_constant_and_keeps_four_real_regions() {
    // x=256*u(u-1/4)(u-1/2)(u-3/4)(u-1), y=u*x；6阶Bernstein控制点。
    let curve = ParametricCurve::Bezier {
        control_points: vec![
            xyz(0.0, 0.0),
            xyz(4.0, 0.0),
            xyz(-16.0 / 3.0, 8.0 / 5.0),
            xyz(0.0, -26.0 / 5.0),
            xyz(16.0 / 3.0, 104.0 / 15.0),
            xyz(-4.0, -4.0),
            xyz(0.0, 0.0),
        ],
    };
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let p = curve.point_at(t);
        assert!(p.x.abs() < 1.0e-5 && p.y.abs() < 1.0e-5);
    }
    assert!(curve.point_at(0.125).x.abs() > 0.5);
    assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 1.0e-5), None);
    let hits = curve.self_intersections(1.0e-5).unwrap().intersections;
    assert!(!hits.is_empty());
    assert!(
        hits.iter()
            .all(|h| (0.0..=1.0).contains(&h.t1) && (0.0..=1.0).contains(&h.t2.unwrap())),
        "{hits:?}"
    );
    let result = build_planar_arrangement(&[input(curve)], options());
    assert_eq!(result.faces.len(), 4, "{result:#?}");
    // 独立有理数积分：x*y'−y*x'=x²，1/2∫[0,1]x²du。
    assert_legacy_area_regression(&result, 80.0 / 693.0);
}

#[test]
fn native_open_t_branches_do_not_create_a_bounded_face() {
    let curves = [
        ("left", xyz(-2.0, 0.0), xyz(0.0, 0.0)),
        ("right", xyz(0.0, 0.0), xyz(2.0, 0.0)),
        ("up", xyz(0.0, 0.0), xyz(0.0, 2.0)),
    ]
    .map(|(source_id, start, end)| PlanarCurveInput {
        source_id,
        curve: ParametricCurve::Line { start, end },
    });
    let result = build_planar_arrangement(&curves, options());
    assert!(
        validate_planar_arrangement(&result).is_valid(),
        "{result:#?}"
    );
    assert_eq!(result.nodes.len(), 4);
    assert_eq!(result.half_edges.len(), 6);
    assert_eq!(result.open_components, 1);
    assert!(result.faces.is_empty(), "纯开放枝的twin回走不能形成有界面");
}

#[test]
fn native_nested_non_twin_rings_keep_the_true_hole() {
    let curves = [("outer", 2.0_f32), ("inner", 0.5)].map(|(source_id, radius)| PlanarCurveInput {
        source_id,
        curve: ParametricCurve::Circle {
            center: xyz(0.0, 0.0),
            rim: xyz(radius, 0.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
        },
    });
    let result = build_planar_arrangement(&curves, options());
    assert!(
        validate_planar_arrangement(&result).is_valid(),
        "{result:#?}"
    );
    assert_eq!(result.faces.len(), 2);
    let annulus = result
        .faces
        .iter()
        .find(|f| f.inner_cycles.len() == 1)
        .unwrap();
    let disk = result
        .faces
        .iter()
        .find(|f| f.inner_cycles.is_empty())
        .unwrap();
    assert!((f64::from(annulus.signed_area) - core::f64::consts::PI * 3.75).abs() < 1.0e-4);
    assert!((f64::from(disk.signed_area) - core::f64::consts::PI * 0.25).abs() < 1.0e-4);
    assert_ne!(
        result.cycles[annulus.outer_cycle].source_ids,
        result.cycles[annulus.inner_cycles[0]].source_ids
    );
}

#[test]
fn native_closed_leaf_reports_original_simpson_bias_separately_from_topology() {
    for reverse in [false, true] {
        let result = build_planar_arrangement(&[input(closed(reverse))], options());
        let observed = f64::from(result.faces[0].signed_area);
        // 独立多项式原函数给8/15；quartic的16步Simpson截断偏差恰为1/30720。
        let exact = 8.0 / 15.0;
        let legacy_bias = 1.0 / 30720.0;
        assert!(
            (observed - (exact + legacy_bias)).abs() < 2.0e-6,
            "{observed}"
        );
        assert!(
            (observed - exact).abs() > 2.0e-5,
            "该case必须如实暴露旧积分误差，不能伪称1e-5精度"
        );
    }
}
