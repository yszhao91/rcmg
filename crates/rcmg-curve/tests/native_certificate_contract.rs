//! 原生f64的完整区间证书；已知解析正负控，不用舍入相等证明同一性。
#[path = "support/native_edit_fixtures.rs"]
mod fixtures;
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
type Curve = ParametricCurve<f64>;

#[test]
fn native_identity_certifies_ten_original_representations_and_reverse_intervals() {
    let curves = fixtures::curves();
    assert_eq!(curves.len(), 10);
    for c in curves {
        assert!(c.is_valid());
        let d = c.domain();
        assert_eq!(c.coincident_interval(&c.clone(), d, d, 0.0), Some(true));
        assert_eq!(c.coincident_interval(&c, d, (d.1, d.0), 0.0), Some(true));
        assert_eq!(c.coincident_interval(&c, (d.0, d.0), d, 0.0), None);
    }
}

#[test]
fn reverse_line_complement_is_exact_even_when_world_samples_alias() {
    let a = Curve::Line {
        start: XYZ::new(1e16, 0.0, 0.0),
        end: XYZ::new(1e16 + 4.0, 0.0, 0.0),
    };
    let Curve::Line { start, end } = a else {
        unreachable!()
    };
    let b = Curve::Line {
        start: end,
        end: start,
    };
    assert_eq!(
        a.coincident_interval(&b, (0.125, 0.75), (0.875, 0.25), 0.0),
        Some(true)
    );
    let u = f64::from_bits(1);
    assert_eq!(1.0 - u, 1.0); // 舍入补数相同不代表数学补数相同。
    assert_eq!(a.point_at(u), b.point_at(1.0));
    assert_eq!(a.coincident_interval(&b, (u, 0.5), (1.0, 0.5), 1.0), None);
}

#[test]
fn native_line_degeneracy_handles_small_large_and_translated_features() {
    for scale in [1e-200, 1.0, 1e200] {
        let c = Curve::Line {
            start: XYZ::ZERO,
            end: XYZ::new(scale, 0.0, scale),
        };
        assert_eq!(
            c.planar_interval_is_degenerate((0.0, 1.0), 2.0 * scale),
            Some(true)
        );
        assert_eq!(
            c.planar_interval_is_degenerate((0.0, 1.0), 0.5 * scale),
            Some(false)
        );
        assert_eq!(
            c.planar_interval_is_degenerate((0.0, 1.0), scale),
            if scale == 1.0 { Some(true) } else { None }
        );
    }
    let c = Curve::Line {
        start: XYZ::new(1e16, 0.0, 0.0),
        end: XYZ::new(1e16 + 2.0, 0.0, 1.0),
    };
    assert_eq!(
        c.planar_interval_is_degenerate((0.0, 0.125), 0.5),
        Some(true)
    );
}

#[test]
fn native_line_exact_boundary_uses_existing_eft_inside_its_proven_domain() {
    for scale in [2.0_f64.powi(-90), 1.0, 2.0_f64.powi(90)] {
        let c = Curve::Line {
            start: XYZ::ZERO,
            end: XYZ::new(3.0 * scale, 4.0 * scale, 0.0),
        };
        let radius = 5.0 * scale; // 整数3²+4²=5²，二进制缩放保持精确。
        assert_eq!(
            c.planar_interval_is_degenerate((0.0, 1.0), radius),
            Some(true)
        );
        assert_eq!(
            c.planar_interval_is_degenerate((0.0, 1.0), f64::from_bits(radius.to_bits() - 1)),
            Some(false)
        );
        assert_eq!(
            c.planar_interval_is_degenerate((0.0, 1.0), f64::from_bits(radius.to_bits() + 1)),
            Some(true)
        );
    }
}

#[test]
fn native_bezier_and_nurbs_keep_full_interval_bounds_and_original_parameter_domain() {
    for scale in [1e-200, 1.0, 1e200] {
        let points = vec![
            XYZ::ZERO,
            XYZ::new(scale, scale, 0.0),
            XYZ::new(2.0 * scale, 0.0, 0.0),
        ];
        let bezier = Curve::Bezier {
            control_points: points.clone(),
        };
        let nurbs = Curve::BSpline {
            degree: 2,
            control_points: points,
            knots: vec![2.0, 2.0, 2.0, 5.0, 5.0, 5.0],
            weights: vec![1.0; 3],
            closed: false,
        };
        for (c, range) in [(bezier, (0.0, 1.0)), (nurbs, (2.0, 5.0))] {
            assert_eq!(
                c.planar_interval_is_degenerate(range, 4.0 * scale),
                Some(true)
            );
            assert_eq!(c.planar_interval_is_degenerate(range, 0.1 * scale), None);
            assert_eq!(
                c.planar_interval_is_degenerate((range.0 - 1.0, range.1), scale),
                None
            );
        }
    }
}

#[test]
fn closed_nurbs_endpoint_policy_and_xy_constant_sources_are_not_confused() {
    let mut c = Curve::BSpline {
        degree: 1,
        control_points: vec![XYZ::ZERO, XYZ::new(3.0, 0.0, 1.0), XYZ::new(3.0, 0.0, 2.0)],
        knots: vec![2.0, 2.0, 3.0, 5.0, 5.0],
        weights: vec![1.0; 3],
        closed: false,
    };
    assert_eq!(c.planar_interval_is_degenerate((4.5, 5.0), 0.1), Some(true));
    if let Curve::BSpline { closed, .. } = &mut c {
        *closed = true;
    }
    assert_eq!(c.planar_interval_is_degenerate((4.5, 5.0), 0.1), None);
    let vertical = Curve::Line {
        start: XYZ::new(1.0, 2.0, 0.0),
        end: XYZ::new(1.0, 2.0, 1e200),
    };
    assert_eq!(
        vertical.planar_interval_is_degenerate((0.0, 1.0), f64::from_bits(1)),
        Some(true)
    );
}

#[test]
fn native_arc_plateau_and_invalid_inputs_preserve_uncertainty() {
    let arc = Curve::CircularArc {
        center: XYZ::ZERO,
        start: XYZ::X,
        end: XYZ::Y,
        normal: XYZ::Z,
        clockwise: false,
    };
    assert_eq!(
        arc.planar_interval_is_degenerate((0.0, f64::EPSILON / 2.0), 1e-200),
        Some(true)
    );
    assert_eq!(arc.planar_interval_is_degenerate((0.0, 1e-7), 1e-200), None);
    for tolerance in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            arc.planar_interval_is_degenerate((0.0, 1.0), tolerance),
            None
        );
    }
    let invalid = Curve::BSpline {
        degree: 2,
        control_points: vec![XYZ::ZERO; 3],
        knots: vec![],
        weights: vec![1.0; 3],
        closed: false,
    };
    assert_eq!(
        invalid.planar_interval_is_degenerate((0.0, 1.0), 1e-4),
        None
    );
    assert_eq!(
        invalid.coincident_interval(&invalid, (0.0, 1.0), (0.0, 1.0), 0.0),
        None
    );
}
