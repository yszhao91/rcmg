//! 原生正权B-Spline界必须对应同一求值器与闭端点政策，不能沿用旧缺失注释。
use rcmg_core::XYZ;
use rcmg_curve::{Curve, ParametricCurve, curve_plane_intersection};
use rcmg_geometry::Plane;
#[test]
fn positive_weight_native_spline_bounds_cover_small_large_and_nonunit_domains() {
    for scale in [1e-100, 1., 1e100] {
        let c = ParametricCurve::<f64>::BSpline {
            degree: 1,
            control_points: vec![XYZ::ZERO, XYZ::new(2. * scale, 3. * scale, 4. * scale)],
            knots: vec![2., 2., 5., 5.],
            weights: vec![1e-200; 2],
            closed: false,
        };
        assert!(c.is_valid());
        let (lo, hi) = Curve::conservative_bounds(&c, (3., 4.)).unwrap();
        for t in [3., 3.25, 3.5, 3.75, 4.] {
            let p = c.point_at(t);
            for ((a, b), v) in [lo.x, lo.y, lo.z]
                .into_iter()
                .zip([hi.x, hi.y, hi.z])
                .zip([p.x, p.y, p.z])
            {
                assert!(a <= v && b >= v, "scale{scale}: {a} <= {v} <= {b}");
            }
        }
        let p = c.point_at(3.5);
        assert!((p.x / scale - 1.).abs() < 1e-14);
        assert!((p.y / scale - 1.5).abs() < 1e-14);
    }
}
#[test]
fn closed_native_endpoint_is_included_but_no_early_periodic_alias() {
    let c = ParametricCurve::<f64>::BSpline {
        degree: 1,
        control_points: vec![XYZ::ZERO, XYZ::new(3., 0., 0.), XYZ::new(3., 0., 0.)],
        knots: vec![-1e16, -1e16, 0., 5., 5.],
        weights: vec![1.; 3],
        closed: true,
    };
    let (lo, hi) = Curve::conservative_bounds(&c, (2., 4.)).unwrap();
    assert!(lo.x <= 3. && hi.x >= 3.);
    assert!(lo.x > 2.9);
    assert_eq!(c.point_at(4.).x, 3.);
    let (lo, hi) = Curve::conservative_bounds(&c, (4.5, 5.)).unwrap();
    assert!(lo.x <= 0. && hi.x >= 3.);
    assert_eq!(c.point_at(5.).x, 0.);
    assert!(Curve::conservative_bounds(&c, (-1e16 - 2., 4.)).is_none());
}
#[test]
fn same_parametric_spline_type_now_drives_checked_plane_search() {
    let c = ParametricCurve::<f64>::BSpline {
        degree: 3,
        control_points: vec![
            XYZ::new(0., -1., 0.),
            XYZ::new(1., 1., 0.),
            XYZ::new(2., 1., 0.),
            XYZ::new(3., -1., 0.),
        ],
        knots: vec![2., 2., 2., 2., 5., 5., 5., 5.],
        weights: vec![1e-200; 4],
        closed: false,
    };
    let r = curve_plane_intersection(&c, &Plane::xz(), 1e-8).unwrap();
    assert!(r.is_complete_within_tolerance(), "{r:?}");
    assert_eq!(r.intersections.len(), 2);
    let mut hits = r.intersections;
    hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
    for (h, u) in hits
        .iter()
        .zip([0.5 - 3.0_f64.sqrt() / 6., 0.5 + 3.0_f64.sqrt() / 6.])
    {
        assert!((h.t1 - (2. + 3. * u)).abs() < 3e-8);
    }
}

#[test]
fn bound_capacity_and_invalid_ranges_do_not_reclassify_legal_geometry() {
    let degree = 64;
    let mut knots = vec![0.0_f64; degree + 1];
    knots.extend(vec![1.; degree + 1]);
    let c = ParametricCurve::<f64>::BSpline {
        degree,
        control_points: vec![XYZ::ZERO; degree + 1],
        knots,
        weights: vec![1.; degree + 1],
        closed: false,
    };
    assert!(c.is_valid());
    assert!(Curve::conservative_bounds(&c, (0., 1.)).is_none());
    let c = ParametricCurve::<f64>::BSpline {
        degree: 1,
        control_points: vec![XYZ::ZERO, XYZ::X],
        knots: vec![2., 2., 5., 5.],
        weights: vec![1.; 2],
        closed: false,
    };
    for range in [(1., 3.), (3., 6.), (3., 3.), (f64::NAN, 4.)] {
        assert!(Curve::conservative_bounds(&c, range).is_none());
    }
}
