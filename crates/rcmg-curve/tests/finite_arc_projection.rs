//! 解析几何独立对照，不用待测投影生成期望值。
use rcmg_core::XYZ;
use rcmg_curve::{
    ArcProjectionError as Error, ArcProjectionLocation as Hit, ParametricCurve as Curve,
};

fn quadrant(r: f64, clockwise: bool) -> Curve<f64> {
    Curve::CircularArc {
        center: XYZ::ZERO,
        start: XYZ::new(r, 0., 0.),
        end: XYZ::new(0., r, 0.),
        normal: XYZ::new(0., 0., 3.),
        clockwise,
    }
}

#[test]
fn bounded_projection_clips_at_endpoints_and_reports_ambiguity() {
    let arc = quadrant(1., false);
    for (x, y, expected, t) in [
        (1., -1., Hit::Start, 0.),
        (-1., 1., Hit::End, 1.),
        (0., 1., Hit::End, 1.),
        (1., 0., Hit::Start, 0.),
        (-1., -1., Hit::BothEndpoints, 0.),
        (0., 0., Hit::Axis, 0.),
    ] {
        let q = XYZ::new(x, y, 7.);
        let hit = arc.project_circular_arc(q).unwrap();
        assert_eq!((hit.location, hit.parameter), (expected, t));
        assert_eq!(arc.nearest_parameter(q), t);
        assert_eq!(hit.point, XYZ::new(1. - t, t, 0.));
    }
}

#[test]
fn directed_complements_and_extreme_metre_scales() {
    for r in [1e-180, 1., 1e180] {
        for clockwise in [true, false] {
            let sign = if clockwise { -1. } else { 1. };
            let arc = quadrant(r, clockwise);
            let hit = arc
                .project_circular_arc(XYZ::new(sign * r, sign * r, 2. * r))
                .unwrap();
            assert_eq!(hit.location, Hit::Interior);
            assert!((hit.parameter - 0.5).abs() < 1e-14);
            assert!((hit.point.x / r - sign * std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-14);
            assert!((hit.distance_m / r - (std::f64::consts::SQRT_2 - 1.).hypot(2.)).abs() < 1e-14);
        }
    }
}

#[test]
fn native_f32_vertical_plane_crossing_angle_seam() {
    let arc: Curve = Curve::CircularArc {
        center: XYZ::new(0., 7., 1.),
        start: XYZ::new(1., 7., 0.),
        end: XYZ::new(1., 7., 2.),
        normal: XYZ::new(0., -2., 0.),
        clockwise: false,
    };
    let hit = arc.project_circular_arc(XYZ::new(3., -9., 1.)).unwrap();
    assert_eq!(hit.location, Hit::Interior);
    assert!((hit.parameter - 0.5).abs() < 1e-6);
    assert!((hit.point.x - std::f32::consts::SQRT_2).abs() < 1e-6);
}

#[test]
fn checked_input_does_not_reinterpret_invalid_arcs() {
    let q = XYZ::ZERO;
    let mut arc = quadrant(1., false);
    assert_eq!(
        arc.project_circular_arc(XYZ::new(f64::NAN, 0., 0.)),
        Err(Error::NonFinite)
    );
    for (value, error) in [
        (XYZ::new(0., 2., 0.), Error::InconsistentRadius),
        (XYZ::new(0., 0., 1.), Error::InconsistentPlane),
        (XYZ::new(1., 0., 0.), Error::Degenerate),
        (q, Error::Degenerate),
    ] {
        if let Curve::CircularArc { end, .. } = &mut arc {
            *end = value;
        }
        assert_eq!(arc.project_circular_arc(q), Err(error));
    }
    let line = Curve::Line {
        start: q,
        end: XYZ::new(1., 0., 0.),
    };
    assert_eq!(line.project_circular_arc(q), Err(Error::NotCircularArc));
}
