//! XY左侧/产品径向约定分开，原生f32/f64同一解析类型及实际数值范围。
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::{OffsetError, ParametricCurve};

fn scales<T: FloatScalar>(values: &[f64]) {
    for &s in values {
        let s = T::from_f64(s);
        let d = s * T::from_f64(0.1);
        let source = ParametricCurve::Line {
            start: XYZ::ZERO,
            end: XYZ::new(s, T::ZERO, T::ZERO),
        };
        let before = source.clone();
        let out = source.offset_analytic_2d(d).unwrap();
        let ParametricCurve::Line { start, end } = out else {
            panic!("保Line");
        };
        let eps = T::from_f64(32.) * T::EPSILON;
        assert!((start.y / s - T::from_f64(0.1)).abs() < eps);
        assert!((end.y / s - T::from_f64(0.1)).abs() < eps);
        let point = XYZ::new(s * T::from_f64(3.), d, T::ZERO);
        assert!((source.offset_distance_2d(point).unwrap() / s - T::from_f64(0.1)).abs() < eps);
        assert_eq!(source, before);
    }
}
#[test]
fn native_f32_and_f64_lines_cover_small_large_and_infinite_support_picks() {
    scales::<f32>(&[1e-30, 1e-12, 1., 1e20, 1e30]);
    scales::<f64>(&[1e-300, 1e-100, 1., 1e100, 1e300]);
}
#[test]
fn reversed_line_and_slanted_source_preserve_direction_and_z() {
    let c = ParametricCurve::<f64>::Line {
        start: XYZ::new(2., 0., 7.),
        end: XYZ::new(0., 0., -9.),
    };
    let out = c.offset_analytic_2d(0.5).unwrap();
    let ParametricCurve::Line { start, end } = out else {
        panic!("保Line");
    };
    assert_eq!(start, XYZ::new(2., -0.5, 7.));
    assert_eq!(end, XYZ::new(0., -0.5, -9.));
    assert_eq!(c.offset_distance_2d(XYZ::new(6., -0.5, 100.)).unwrap(), 0.5);
}
#[test]
fn circular_left_policy_tracks_normal_and_clockwise_without_changing_native_metadata() {
    for normal in [XYZ::Z, -XYZ::Z] {
        let circle = ParametricCurve::<f64>::Circle {
            center: XYZ::ZERO,
            rim: XYZ::new(2., 0., 0.),
            normal,
        };
        let ParametricCurve::Circle { rim, normal: n, .. } =
            circle.offset_analytic_2d(0.5).unwrap()
        else {
            panic!("保Circle");
        };
        let sign = normal.z;
        assert_eq!(rim.x, 2. - 0.5 * sign);
        assert_eq!(n, normal);
        assert_eq!(circle.offset_distance_2d(rim).unwrap(), 0.5);
        for clockwise in [false, true] {
            let arc = ParametricCurve::CircularArc {
                center: XYZ::ZERO,
                start: XYZ::new(2., 0., 0.),
                end: XYZ::new(0., 2., 0.),
                normal,
                clockwise,
            };
            let out = arc.offset_analytic_2d(0.5).unwrap();
            let ParametricCurve::CircularArc {
                start,
                end,
                normal: n,
                clockwise: cw,
                ..
            } = out
            else {
                panic!("保Arc");
            };
            let r = 2. - 0.5 * sign * if clockwise { -1. } else { 1. };
            assert_eq!(start, XYZ::new(r, 0., 0.));
            assert_eq!(end, XYZ::new(0., r, 0.));
            assert_eq!(n, normal);
            assert_eq!(cw, clockwise);
            assert_eq!(arc.domain(), (0., 1.));
            assert_eq!(arc.offset_distance_2d(start).unwrap(), 0.5);
        }
    }
}
#[test]
fn radial_small_large_and_zero_identity_do_not_have_world_length_thresholds() {
    for scale in [1e-300_f64, 1e-100, 1., 1e100, 1e300] {
        let c = ParametricCurve::Circle {
            center: XYZ::ZERO,
            rim: XYZ::new(scale, 0., 0.),
            normal: XYZ::Z,
        };
        let ParametricCurve::Circle { rim, .. } = c.offset_analytic_2d(-scale * 0.1).unwrap()
        else {
            panic!("保Circle");
        };
        assert!((rim.x / scale - 1.1).abs() < 1e-14);
        assert_eq!(c.offset_analytic_2d(0.).unwrap(), c);
    }
    let point = ParametricCurve::<f64>::Line {
        start: XYZ::ZERO,
        end: XYZ::ZERO,
    };
    assert_eq!(point.offset_analytic_2d(0.).unwrap(), point);
    assert_eq!(
        point.offset_analytic_2d(1.),
        Err(OffsetError::InvalidDirection)
    );
}
#[test]
fn invalid_unsupported_collapsed_and_unrepresentable_results_are_explicit() {
    let circle = ParametricCurve::<f64>::Circle {
        center: XYZ::ZERO,
        rim: XYZ::X,
        normal: XYZ::Z,
    };
    assert_eq!(
        circle.offset_analytic_2d(1.),
        Err(OffsetError::InvalidDomain)
    );
    assert_eq!(
        circle.offset_analytic_2d(2.),
        Err(OffsetError::InvalidDomain)
    );
    assert_eq!(
        circle.offset_analytic_2d(f64::NAN),
        Err(OffsetError::InvalidOptions)
    );
    assert_eq!(
        circle.offset_analytic_2d(1e-100),
        Err(OffsetError::NumericResolution)
    );
    assert_eq!(
        circle.offset_distance_2d(XYZ::new(f64::NAN, 0., 0.)),
        Err(OffsetError::InvalidSample)
    );
    let slanted = ParametricCurve::<f64>::Circle {
        center: XYZ::ZERO,
        rim: XYZ::X,
        normal: XYZ::Y,
    };
    assert_eq!(
        slanted.offset_analytic_2d(0.1),
        Err(OffsetError::UnsupportedRepresentation)
    );
    let bezier = ParametricCurve::Bezier {
        control_points: vec![XYZ::<f64>::ZERO, XYZ::X],
    };
    assert_eq!(
        bezier.offset_analytic_2d(0.1),
        Err(OffsetError::UnsupportedRepresentation)
    );
    let invalid = ParametricCurve::Line {
        start: XYZ::ZERO,
        end: XYZ::new(f64::NAN, 0., 0.),
    };
    assert_eq!(
        invalid.offset_analytic_2d(1.),
        Err(OffsetError::InvalidDomain)
    );
    let huge = ParametricCurve::Circle {
        center: XYZ::ZERO,
        rim: XYZ::new(1e308, 0., 0.),
        normal: XYZ::Z,
    };
    assert_eq!(
        huge.offset_analytic_2d(-1e308),
        Err(OffsetError::NumericRange)
    );
}
#[test]
fn general_curve_pick_reuses_original_candidate_and_unit_left_normal() {
    for scale in [1e-12_f64, 1., 1e100] {
        let c = ParametricCurve::Bezier {
            control_points: vec![
                XYZ::ZERO,
                XYZ::new(scale, 2. * scale, 0.),
                XYZ::new(2. * scale, 0., 0.),
            ],
        };
        let point = XYZ::new(scale, 1.2 * scale, 0.);
        assert!((c.offset_distance_2d(point).unwrap() / scale - 0.2).abs() < 1e-12);
    }
}
#[test]
fn malformed_arc_support_and_line_arithmetic_range_are_not_silent_success() {
    let arc = ParametricCurve::<f64>::CircularArc {
        center: XYZ::ZERO,
        start: XYZ::X,
        end: XYZ::new(0., 2., 0.),
        normal: XYZ::Z,
        clockwise: false,
    };
    assert_eq!(arc.offset_analytic_2d(0.1), Err(OffsetError::InvalidDomain));
    assert_eq!(
        arc.offset_distance_2d(XYZ::X),
        Err(OffsetError::InvalidDomain)
    );
    let arc = ParametricCurve::CircularArc {
        center: XYZ::ZERO,
        start: XYZ::X,
        end: XYZ::new(0., 1., 1.),
        normal: XYZ::Z,
        clockwise: false,
    };
    assert_eq!(
        arc.offset_distance_2d(XYZ::X),
        Err(OffsetError::UnsupportedRepresentation)
    );
    let line = ParametricCurve::<f64>::Line {
        start: XYZ::new(-1e308, 0., 0.),
        end: XYZ::new(1e308, 0., 0.),
    };
    assert_eq!(line.offset_analytic_2d(1.), Err(OffsetError::NumericRange));
}
#[test]
fn unrepresentable_output_shape_cannot_collapse_to_a_false_success() {
    let line = ParametricCurve::<f64>::Line {
        start: XYZ::ZERO,
        end: XYZ::new(1., 1., 0.),
    };
    assert_eq!(
        line.offset_analytic_2d(1e300),
        Err(OffsetError::NumericResolution)
    );
    let center = 1e300_f64;
    let rim = f64::from_bits(center.to_bits() + 1);
    let radius = rim - center;
    let circle = ParametricCurve::Circle {
        center: XYZ::new(center, 0., 0.),
        rim: XYZ::new(rim, 0., 0.),
        normal: XYZ::Z,
    };
    assert_eq!(
        circle.offset_analytic_2d(radius * 0.75),
        Err(OffsetError::NumericResolution)
    );
}
