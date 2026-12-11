//! 精确编辑的原生精度/参数/形状合同，独立解析及采样核对。
use rcmg_core::XYZ;
use rcmg_curve::{ClosedCurveSegment, CurveEditError, ParametricCurve};
#[path = "support/native_edit_fixtures.rs"]
mod fixtures;
fn near(a: XYZ<f64>, b: XYZ<f64>, tolerance: f64) {
    for (x, y) in [(a.x, b.x), (a.y, b.y), (a.z, b.z)] {
        assert!(
            (x - y).abs() <= tolerance,
            "{a:?} != {b:?}, tol={tolerance}"
        );
    }
}
fn matches_range(
    original: &ParametricCurve<f64>,
    part: &ParametricCurve<f64>,
    a: f64,
    b: f64,
    tolerance: f64,
) {
    assert!(part.is_valid());
    let (c, d) = part.domain();
    for i in 0..=64 {
        let f = i as f64 / 64.0;
        near(
            part.point_at(c + (d - c) * f),
            original.point_at(a + (b - a) * f),
            tolerance,
        );
    }
}
#[test]
fn all_ten_families_keep_exact_subinterval_and_source_unchanged() {
    for curve in fixtures::curves() {
        let before = curve.clone();
        let (a, b) = curve.domain();
        let first = a + (b - a) * 0.23;
        let last = a + (b - a) * 0.79;
        let part = curve.segment_between(first, last).unwrap();
        matches_range(&curve, &part, first, last, 2e-13);
        assert_eq!(part, curve.segment_between(last, first).unwrap());
        assert_eq!(curve, before);
        if !matches!(
            curve,
            ParametricCurve::Circle { .. } | ParametricCurve::Ellipse { .. }
        ) {
            let (left, right) = curve.split_at(first).unwrap();
            matches_range(&curve, &left, a, first, 2e-13);
            matches_range(&curve, &right, first, b, 2e-13);
        }
    }
}
#[test]
fn large_origin_and_millimeter_geometry_survive_native_f64_editing() {
    let origin = 16_777_216.0;
    let c = ParametricCurve::Line {
        start: XYZ::new(origin, 0.0, 0.0),
        end: XYZ::new(origin + 0.125, 0.25, 0.0),
    };
    let (left, right) = c.split_at(0.25).unwrap();
    assert_eq!(left.point_at(1.0), XYZ::new(origin + 0.03125, 0.0625, 0.0));
    assert_eq!(left.point_at(1.0), right.point_at(0.0));
    let tiny = ParametricCurve::Parabola {
        vertex: XYZ::ZERO,
        axis: XYZ::new(0.0, 1.0, 0.0),
        lateral: XYZ::new(1.0, 0.0, 0.0),
        min_parameter: 1e-12,
        max_parameter: 2e-12,
    };
    let (a, b) = tiny.split_at(1.25e-12).unwrap();
    assert_eq!(a.domain().1, 1.25e-12);
    assert_eq!(b.domain().0, 1.25e-12);
    near(
        a.point_at(1.25e-12),
        XYZ::new(1.25e-12, 1.5625e-24, 0.0),
        1e-38,
    );
}
#[test]
fn closed_complements_and_full_interval_keep_circle_or_ellipse() {
    for c in fixtures::curves().into_iter().filter(|c| {
        matches!(
            c,
            ParametricCurve::Circle { .. } | ParametricCurve::Ellipse { .. }
        )
    }) {
        let tau = core::f64::consts::TAU;
        assert_eq!(c.segment_between(0.0, tau).unwrap(), c);
        let first = 0.2;
        let second = 4.1;
        let a = c
            .closed_segment_between(first, second, ClosedCurveSegment::FirstToSecond)
            .unwrap();
        let b = c
            .closed_segment_between(first, second, ClosedCurveSegment::SecondToFirst)
            .unwrap();
        matches_range(&c, &a, first, second, 1e-14);
        matches_range(&c, &b, second, first + tau, 1e-14);
    }
}
#[test]
fn bernstein_oracle_checks_weighted_quadratic_split() {
    let p = XYZ::new(1.0, 3.0, 0.0);
    let end = XYZ::new(4.0, 0.0, 0.0);
    for weight in [0.0_f64, 0.2, 1.0, 7.0, 1e300] {
        let c = ParametricCurve::RationalQuadratic {
            start: XYZ::ZERO,
            control: p,
            end,
            weight,
        };
        let (a, b) = c.split_at(0.37).unwrap();
        for (part, l, h) in [(&a, 0.0, 0.37), (&b, 0.37, 1.0)] {
            for i in 0..=64 {
                let f = i as f64 / 64.0;
                let t = l + (h - l) * f;
                let scale = weight.max(1.0);
                let wa = (1.0 - t) * (1.0 - t) / scale;
                let wb = 2.0 * t * (1.0 - t) * (weight / scale);
                let wc = t * t / scale;
                let expected = (p * wb + end * wc) / (wa + wb + wc);
                near(part.point_at(f), expected, 1e-13);
            }
        }
    }
}
#[test]
fn invalid_domains_and_unrepresentable_ranges_do_not_publish_success() {
    let c = fixtures::curves().remove(0);
    for t in [f64::NAN, f64::INFINITY, -0.1, 0.0, 1.0, 1.1] {
        assert!(c.split_at(t).is_err());
    }
    assert!(c.segment_between(-1e-12, 0.5).is_err());
    assert!(c.segment_between(0.5, 0.5).is_err());
    let signed = ParametricCurve::RationalQuadratic {
        start: XYZ::ZERO,
        control: XYZ::new(1.0, 1.0, 0.0),
        end: XYZ::new(2.0, 0.0, 0.0),
        weight: -0.5,
    };
    assert_eq!(
        signed.split_at(0.5),
        Err(CurveEditError::UnsupportedSignedWeights)
    );
    let mut closed = fixtures::curves().pop().unwrap();
    if let ParametricCurve::BSpline { closed: c, .. } = &mut closed {
        *c = true;
    }
    assert_eq!(
        closed.split_at(2.5),
        Err(CurveEditError::UnsupportedClosedSpline)
    );
}

#[test]
fn finite_source_outside_edit_representation_range_returns_explicit_error() {
    let source = ParametricCurve::BSpline {
        degree: 2,
        control_points: vec![XYZ::ZERO, XYZ::new(1.0, 1.0, 0.0), XYZ::new(2.0, 0.0, 0.0)],
        weights: vec![1e-300, 1e300, 1e-300],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        closed: false,
    };
    assert!(source.is_valid());
    assert_eq!(source.split_at(0.5), Err(CurveEditError::NumericRange));
    let arc = ParametricCurve::CircularArc {
        center: XYZ::ZERO,
        start: XYZ::new(1.0, 0.0, 0.0),
        end: XYZ::new(0.0, 1.0, 0.0),
        normal: XYZ::Z,
        clockwise: false,
    };
    assert_eq!(
        arc.split_at(f64::EPSILON * 0.5),
        Err(CurveEditError::NumericRange)
    );
}
