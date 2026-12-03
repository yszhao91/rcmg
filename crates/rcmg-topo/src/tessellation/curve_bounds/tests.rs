use super::*;
fn circle(center: XYZ<f32>, normal: XYZ<f32>, x: XYZ<f32>, r: f32) -> CurveGeometry {
    CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction: x,
        radius: r,
        start_angle: -7.,
        end_angle: 12.,
    }
}
fn encloses(bounds: (XYZ<f32>, XYZ<f32>), point: XYZ<f32>) -> bool {
    [bounds.0.x, bounds.0.y, bounds.0.z]
        .into_iter()
        .zip([bounds.1.x, bounds.1.y, bounds.1.z])
        .zip([point.x, point.y, point.z])
        .all(|((lo, hi), p)| lo <= p && p <= hi)
}
#[test]
fn rotated_circle_bound_contains_independent_per_axis_analytic_extrema() {
    let c = XYZ::new(12., -7., 3.);
    let n = XYZ::new(1., 2., 3.);
    let x = XYZ::new(2., -1., 0.);
    let curve = circle(c, n, x, 5.);
    let bounds = analytic_curve_bounds(&curve, (-7., 12.)).unwrap();
    let (u, v) = super::super::curve::circular_arc_axes(n, x);
    for ((center, a), b) in [c.x, c.y, c.z]
        .into_iter()
        .zip([u.x, u.y, u.z])
        .zip([v.x, v.y, v.z])
    {
        let aa = f64::from(a);
        let bb = f64::from(b);
        let radius = 5. * <f64 as rcmg_scalar::Root>::sqrt(aa * aa + bb * bb);
        let axis = if center == c.x {
            0
        } else if center == c.y {
            1
        } else {
            2
        };
        assert!(
            f64::from([bounds.0.x, bounds.0.y, bounds.0.z][axis]) <= f64::from(center) - radius
        );
        assert!(
            f64::from([bounds.1.x, bounds.1.y, bounds.1.z][axis]) >= f64::from(center) + radius
        );
    }
}
#[test]
fn trim_reverse_and_cross_period_use_same_conservative_whole_circle() {
    let c = circle(
        XYZ::new(1., 2., 3.),
        XYZ::new(0., 0., 1.),
        XYZ::new(1., 0., 0.),
        2.,
    );
    assert_eq!(
        analytic_curve_bounds(&c, (-7., 12.)),
        analytic_curve_bounds(&c, (12., -7.))
    );
    assert_eq!(
        analytic_curve_bounds(&c, (0.25, 0.5)),
        analytic_curve_bounds(&c, (-7., 12.))
    );
    let bounds = analytic_curve_bounds(&c, (-7., 12.)).unwrap();
    for a in [
        -7.,
        -core::f32::consts::PI,
        0.,
        core::f32::consts::FRAC_PI_2,
        core::f32::consts::TAU,
        12.,
    ] {
        assert!(encloses(bounds, super::super::curve::evaluate(&c, a)));
    }
}
#[test]
fn tiny_large_and_invalid_analytic_bounds_keep_finite_contract() {
    for r in [f32::from_bits(1), 1e-30, 1e30] {
        let c = circle(
            XYZ::new(0., 0., 0.),
            XYZ::new(0., 0., 1.),
            XYZ::new(1., 0., 0.),
            r,
        );
        let bounds = analytic_curve_bounds(&c, (0., 1.)).unwrap();
        assert!(encloses(bounds, XYZ::new(r, 0., 0.)) && encloses(bounds, XYZ::new(-r, 0., 0.)));
    }
    for r in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(
            analytic_curve_bounds(
                &circle(
                    XYZ::new(0., 0., 0.),
                    XYZ::new(0., 0., 1.),
                    XYZ::new(1., 0., 0.),
                    r
                ),
                (0., 1.)
            )
            .is_none()
        );
    }
    let c = circle(
        XYZ::new(0., 0., 0.),
        XYZ::new(0., 0., 1.),
        XYZ::new(1., 0., 0.),
        1.,
    );
    assert!(analytic_curve_bounds(&c, (0., 0.)).is_none());
    assert!(analytic_curve_bounds(&c, (0., f32::NAN)).is_none());
    assert!(
        analytic_curve_bounds(
            &circle(
                XYZ::new(0., 0., 0.),
                XYZ::new(0., 0., 0.),
                XYZ::new(1., 0., 0.),
                1.
            ),
            (0., 1.)
        )
        .is_none()
    );
}
