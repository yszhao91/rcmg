//! 正权局部控制证书/原Arc端点策略的真实Arrangement消费者；不手造self hit。
#![cfg(feature = "std")]
use rcmg_cad::constraints::ParametricCurve;
use rcmg_core::XYZ;
use rcmg_topo::planar_arrangement::{
    PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput, build_planar_arrangement,
};

fn xyz(x: f32, y: f32) -> XYZ<f32> {
    XYZ::new(x, y, 0.0)
}
fn arc() -> ParametricCurve {
    ParametricCurve::CircularArc {
        center: xyz(-30.0, 0.0),
        start: xyz(-30.0, 12.0),
        end: xyz(-30.0, -12.0),
        normal: XYZ::new(0.0, 0.0, 1.0),
        clockwise: false,
    }
}

#[test]
fn original_explicit_arc_endpoint_plateaus_are_degenerate_both_directions_inclusive() {
    let curve = arc();
    for range in [(0.0, f32::EPSILON), (1.0 - f32::EPSILON, 1.0)] {
        assert_eq!(curve.point_at(range.0), curve.point_at(range.1));
        assert_eq!(curve.interval_is_degenerate(range, 1.0e-4), Some(true));
        assert_eq!(
            curve.interval_is_degenerate((range.1, range.0), 1.0e-4),
            Some(true)
        );
    }
    assert_eq!(curve.point_at(0.0), xyz(-30.0, 12.0));
    assert_eq!(curve.point_at(1.0), xyz(-30.0, -12.0));
}

#[test]
fn interval_just_outside_arc_endpoint_plateau_and_real_arc_remain_unknown() {
    let curve = arc();
    for range in [
        (0.0, f32::from_bits(f32::EPSILON.to_bits() + 1)),
        (f32::from_bits((1.0 - f32::EPSILON).to_bits() - 1), 1.0),
        (0.25, 0.75),
        (0.0, 1.0),
    ] {
        assert_eq!(curve.interval_is_degenerate(range, 1.0e-4), None);
    }
    for range in [(-1.0, 0.0), (1.0, 2.0), (0.0, f32::NAN)] {
        assert_eq!(curve.interval_is_degenerate(range, 1.0e-4), None);
    }
}

#[test]
fn nurbs_local_micro_hull_is_certified_but_nonzero_closed_bezier_leaf_is_preserved() {
    let curve = ParametricCurve::BSpline {
        degree: 3,
        control_points: vec![
            xyz(0.0, 0.0),
            xyz(0.0, 1.0e-6),
            xyz(1.0e-6, 1.0e-6),
            xyz(0.0, 0.0),
        ],
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        weights: vec![1.0; 4],
        closed: true,
    };
    assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 1.0e-4), Some(true));
    assert_eq!(curve.interval_is_degenerate((1.0, 0.0), 1.0e-4), Some(true));
    assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 1.0e-8), None);
    let leaf = ParametricCurve::Bezier {
        control_points: vec![
            xyz(0.0, 0.0),
            xyz(-4.0 / 3.0, 4.0 / 3.0),
            xyz(-4.0 / 3.0, -4.0 / 3.0),
            xyz(0.0, 0.0),
        ],
    };
    assert_eq!(leaf.interval_is_degenerate((0.0, 1.0), 1.0e-4), None);
    let result = build_planar_arrangement(
        &[PlanarCurveInput {
            source_id: "leaf",
            curve: leaf,
        }],
        PlanarArrangementOptions {
            tolerance: 1.0e-4,
            ..Default::default()
        },
    );
    assert_eq!(result.faces.len(), 1);
    assert_eq!(result.half_edges.len(), 2);
}

#[test]
fn malformed_bspline_cannot_panic_or_receive_an_interval_certificate() {
    let curve = ParametricCurve::BSpline {
        degree: 3,
        control_points: vec![xyz(0.0, 0.0)],
        knots: vec![],
        weights: vec![1.0],
        closed: true,
    };
    assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 1.0e-4), None);
}

#[test]
fn control_hull_diameter_threshold_is_exact_and_missing_weights_remain_uncertified() {
    let mut curve = ParametricCurve::BSpline {
        degree: 3,
        control_points: vec![xyz(0.0, 0.0), xyz(3.0, 0.0), xyz(3.0, 4.0), xyz(0.0, 0.0)],
        knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        weights: vec![1.0; 4],
        closed: true,
    };
    assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 5.0), Some(true));
    let below = f32::from_bits(5.0_f32.to_bits() - 1);
    assert_eq!(curve.interval_is_degenerate((0.0, 1.0), below), None);
    if let ParametricCurve::BSpline { weights, .. } = &mut curve {
        weights.clear();
    }
    // 旧point_at宽松缺省不等于is_valid/Arrangement准入；缺失只保持None，不伪造错误或证书。
    assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 5.0), None);
}

#[test]
fn closed_spline_domain_end_includes_periodic_start_even_when_last_span_is_constant() {
    let mut curve = ParametricCurve::BSpline {
        degree: 1,
        control_points: vec![
            xyz(0.0, 0.0),
            xyz(0.0, 0.0),
            xyz(100.0, 0.0),
            xyz(100.0, 0.0),
        ],
        knots: vec![0.0, 0.0, 1.0, 1.0, 2.0, 2.0],
        weights: vec![1.0; 4],
        closed: true,
    };
    for range in [(1.5, 2.0), (2.0, 1.5)] {
        assert_eq!(curve.interval_is_degenerate(range, 1.0e-4), None);
    }
    let ParametricCurve::BSpline { closed, .. } = &mut curve else {
        unreachable!()
    };
    *closed = false;
    for range in [(1.5, 2.0), (2.0, 1.5)] {
        assert_eq!(curve.interval_is_degenerate(range, 1.0e-4), Some(true));
    }
}

#[path = "arrangement_degenerate_interval_contract/bezier.rs"]
mod bezier;
