//! 原生精度、方向和预算的独立oracle，不依赖显示折线或另一个偏移实现。
use rcmg_core::{XYZ, reduction::norm};
use rcmg_curve::{CubicOffsetOptions, OffsetError, ParametricCurve};
type Curve = ParametricCurve<f64>;
fn line() -> ParametricCurve<f64> {
    Curve::Line {
        start: XYZ::ZERO,
        end: XYZ::new(2.0, 0.0, 2.0),
    }
}
#[test]
fn f64_small_and_large_offsets_preserve_scaled_linear_solution() {
    for scale in [1e-200_f64, 1e-12, 1.0, 1e200] {
        let c = Curve::Line {
            start: XYZ::ZERO,
            end: XYZ::new(2.0 * scale, 0.0, 2.0 * scale),
        };
        let out = c.offset_2d(0.25 * scale, 1e-6 * scale).unwrap();
        assert_eq!(out.segments.len(), 1);
        assert_eq!(out.evaluations, 5);
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let p = out.segments[0].point_at(t);
            for (a, b) in [
                (p.x / scale, 2.0 * t),
                (p.y / scale, 0.25),
                (p.z / scale, 2.0 * t),
            ] {
                assert!((a - b).abs() < 1e-14, "scale={scale}: {p:?}");
            }
        }
    }
}
#[test]
fn circle_is_inward_for_positive_left_distance_and_keeps_analytic_radius() {
    for radius in [1e-200_f64, 1e-12, 1.0, 1e200] {
        let c = Curve::Circle {
            center: XYZ::ZERO,
            rim: XYZ::new(radius, 0.0, 0.0),
            normal: XYZ::Z,
        };
        let before = c.clone();
        let out = c.offset_2d(radius * 0.25, radius * 1e-6).unwrap();
        assert_eq!(c, before);
        assert_eq!(out.segments.len(), out.parameter_ranges.len());
        assert!(out.maximum_error <= radius * 1e-6);
        for (part, (a, b)) in out.segments.iter().zip(out.parameter_ranges) {
            for i in 0..=16 {
                let f = i as f64 / 16.0;
                let theta = a + (b - a) * f;
                let p = part.point_at(f);
                let expected = XYZ::new(
                    radius * 0.75 * theta.cos(),
                    radius * 0.75 * theta.sin(),
                    0.0,
                );
                let d = p - expected;
                assert!(
                    norm([d.x, d.y, d.z].into_iter()) <= radius * 3e-6,
                    "r={radius},theta={theta}"
                );
            }
        }
    }
}
#[test]
fn nurbs_native_parameter_ranges_and_cumulative_evaluations_are_preserved() {
    let c = Curve::BSpline {
        degree: 2,
        control_points: vec![XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0), XYZ::new(2.0, 0.0, 0.0)],
        knots: vec![2.0, 2.0, 2.0, 5.0, 5.0, 5.0],
        weights: vec![1.0; 3],
        closed: false,
    };
    let out = c.offset_2d(0.25, 1e-12).unwrap();
    assert_eq!(out.evaluations, 13);
    assert_eq!(
        out.parameter_ranges,
        vec![(2.0, 3.0), (3.0, 4.0), (4.0, 5.0)]
    );
    for (part, (a, b)) in out.segments.iter().zip(out.parameter_ranges) {
        let p = part.point_at(0.37);
        assert!((p.x - 2.0 * (a + (b - a) * 0.37 - 2.0) / 3.0).abs() < 1e-14);
        assert!((p.y - 0.25).abs() < 1e-14);
    }
}
#[test]
fn zero_offset_does_not_require_a_normal_even_for_constant_or_vertical_sources() {
    for c in [
        Curve::Line {
            start: XYZ::ZERO,
            end: XYZ::Z,
        },
        Curve::Bezier {
            control_points: vec![XYZ::ZERO; 3],
        },
    ] {
        let out = c.offset_2d(0.0, 1e-12).unwrap();
        assert!(out.maximum_error <= 1e-12);
    }
    let vertical = Curve::Line {
        start: XYZ::ZERO,
        end: XYZ::Z,
    };
    assert!(matches!(
        vertical.offset_2d(0.25, 1e-6),
        Err(OffsetError::InvalidDirection)
    ));
}
#[test]
fn output_evaluation_depth_and_cancellation_fail_atomically() {
    let c = line();
    let mut o = CubicOffsetOptions::new(1e-6);
    o.max_evaluations = 4;
    assert!(matches!(
        c.offset_2d_with(0.25, o, |_| true),
        Err(OffsetError::EvaluationBudget)
    ));
    o.max_evaluations = 5;
    let mut calls = vec![];
    let out = c
        .offset_2d_with(0.25, o, |n| {
            calls.push(n);
            true
        })
        .unwrap();
    assert_eq!(calls, vec![0, 1, 2, 3, 4]);
    assert_eq!(out.evaluations, 5);
    let mut calls = vec![];
    assert!(matches!(
        c.offset_2d_with(0.25, o, |n| {
            calls.push(n);
            n < 3
        }),
        Err(OffsetError::Cancelled)
    ));
    assert_eq!(calls, vec![0, 1, 2, 3]);
    let circle = Curve::Circle {
        center: XYZ::ZERO,
        rim: XYZ::X,
        normal: XYZ::Z,
    };
    o.max_evaluations = 1000;
    o.max_output_points = 4;
    o.tolerance = 0.01;
    assert!(matches!(
        circle.offset_2d_with(0.25, o, |_| true),
        Err(OffsetError::PointBudget)
    ));
    let e = Curve::Ellipse {
        center: XYZ::ZERO,
        major: XYZ::new(4.0, 0.0, 0.0),
        minor: XYZ::Y,
    };
    o.max_output_points = 1000;
    o.max_depth = 0;
    o.tolerance = 1e-12;
    assert!(matches!(
        e.offset_2d_with(0.25, o, |_| true),
        Err(OffsetError::DepthLimit)
    ));
}
#[test]
fn large_origin_small_feature_and_unrepresentable_displacement_are_distinct() {
    let o = 16_777_216.0;
    let c = Curve::Line {
        start: XYZ::new(o, 0.0, 0.0),
        end: XYZ::new(o + 0.125, 0.0, 0.0),
    };
    let out = c.offset_2d(0.00025, 1e-7).unwrap();
    assert_eq!(
        out.segments[0].point_at(0.5),
        XYZ::new(o + 0.0625, 0.00025, 0.0)
    );
    let c = Curve::Line {
        start: XYZ::new(0.0, 1e200, 0.0),
        end: XYZ::new(1.0, 1e200, 0.0),
    };
    assert!(matches!(
        c.offset_2d(1e-200, 1e-6),
        Err(OffsetError::NumericResolution)
    ));
    for tolerance in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            line().offset_2d(0.25, tolerance),
            Err(OffsetError::InvalidOptions)
        ));
    }
}

#[test]
fn explicit_arc_endpoint_is_preserved_even_when_analytic_jet_uses_start_radius() {
    let c = Curve::CircularArc {
        center: XYZ::ZERO,
        start: XYZ::X,
        end: XYZ::new(0.0, 1.0001, 0.0),
        normal: XYZ::Z,
        clockwise: false,
    };
    let out = c.offset_2d(0.0, 1e-3).unwrap();
    let last = out.segments.last().unwrap();
    assert_eq!(last.point_at(1.0), c.point_at(1.0));
    let out = c.offset_2d(0.1, 1e-3).unwrap();
    let p = out.segments.last().unwrap().point_at(1.0);
    assert!((p.y - 0.9001).abs() < 1e-14);
}

#[test]
fn huge_vertical_tangent_does_not_erase_real_xy_left_direction() {
    let c = Curve::Line {
        start: XYZ::ZERO,
        end: XYZ::new(1e-200, 0.0, 1e200),
    };
    let out = c.offset_2d(0.25, 1e186).unwrap();
    let p = out.segments[0].point_at(0.5);
    assert_eq!(p.y, 0.25);
    assert!((p.x / 1e-200 - 0.5).abs() < 1e-14);
    assert!((p.z / 1e200 - 0.5).abs() < 1e-14);
}
