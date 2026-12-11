use rcmg_core::XYZ;
use rcmg_curve::{ParametricCurve, curve_plane_intersection};
use rcmg_geometry::Plane;
#[test]
fn same_side_endpoints_cannot_exclude_two_actual_plane_roots() {
    let curve = ParametricCurve::<f64>::Bezier {
        control_points: vec![
            XYZ::new(0., -1., 0.),
            XYZ::new(1., 1., 0.),
            XYZ::new(2., 1., 0.),
            XYZ::new(3., -1., 0.),
        ],
    };
    let report = curve_plane_intersection(&curve, &Plane::xz(), 1e-8).unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    let hits = report.intersections;
    assert_eq!(
        hits.len(),
        2,
        "same-side endpoints hide two actual crossings"
    );
}

#[test]
fn same_side_disjoint_bounds_and_scale_changes_have_distinct_reports() {
    for scale in [1e-100, 1., 1e100] {
        let curve = ParametricCurve::<f64>::Bezier {
            control_points: vec![
                XYZ::new(0., -scale, 0.),
                XYZ::new(scale, scale, 0.),
                XYZ::new(2. * scale, scale, 0.),
                XYZ::new(3. * scale, -scale, 0.),
            ],
        };
        let report = curve_plane_intersection(
            &curve,
            &Plane {
                origin: XYZ::ZERO,
                normal: XYZ::Y * scale,
            },
            scale * 1e-8,
        )
        .unwrap();
        assert!(
            report.is_complete_within_tolerance(),
            "scale{scale}: {report:?}"
        );
        let mut hits = report.intersections;
        hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
        assert_eq!(hits.len(), 2);
        for (hit, expected) in hits
            .iter()
            .zip([0.5 - 3.0_f64.sqrt() / 6., 0.5 + 3.0_f64.sqrt() / 6.])
        {
            assert!((hit.t1 - expected).abs() < 1e-8);
            assert!(hit.point.y.abs() <= scale * 1e-8);
            assert!(hit.t2.is_none());
        }
        let disjoint = curve_plane_intersection(
            &curve,
            &Plane {
                origin: XYZ::new(0., 2. * scale, 0.),
                normal: XYZ::Y,
            },
            scale * 1e-8,
        )
        .unwrap();
        assert!(disjoint.is_complete_within_tolerance());
        assert!(disjoint.intersections.is_empty());
        assert_eq!(disjoint.visited_regions, 1);
    }
}

#[test]
fn budgets_keep_unresolved_native_ranges_instead_of_returning_false_disjoint() {
    use rcmg_curve::{
        CurveIntersectionOptions, UnresolvedReason, curve_plane_intersection_with_options,
    };
    let curve = ParametricCurve::<f64>::Bezier {
        control_points: vec![
            XYZ::new(0., -1., 0.),
            XYZ::new(1., 1., 0.),
            XYZ::new(2., 1., 0.),
            XYZ::new(3., -1., 0.),
        ],
    };
    let mut options = CurveIntersectionOptions::<f64, 1>::new(1e-9);
    options.maximum_regions = 1;
    let report = curve_plane_intersection_with_options(&curve, &Plane::xz(), options).unwrap();
    assert_eq!(report.visited_regions, 1);
    assert!(!report.is_complete_within_tolerance());
    assert!(
        report
            .unresolved
            .iter()
            .all(|r| r.reason == UnresolvedReason::RegionBudget)
    );
    assert_eq!(
        report
            .unresolved
            .iter()
            .map(|r| r.ranges[0].1 - r.ranges[0].0)
            .sum::<f64>(),
        1.
    );
    options.maximum_regions = 16384;
    let retry = curve_plane_intersection_with_options(&curve, &Plane::xz(), options).unwrap();
    assert!(retry.is_complete_within_tolerance());
    assert_eq!(retry.intersections.len(), 2);
    options.parameter_tolerance = [1.];
    let limited = curve_plane_intersection_with_options(&curve, &Plane::xz(), options).unwrap();
    assert_eq!(
        limited.unresolved[0].reason,
        UnresolvedReason::ParameterResolution
    );
    assert_eq!(limited.unresolved[0].ranges, [(0., 1.)]);
}

#[test]
fn plane_and_tolerance_validation_are_errors_not_empty_success() {
    use rcmg_curve::CurveIntersectionError;
    let curve = ParametricCurve::<f64>::Line {
        start: XYZ::new(0., -1., 0.),
        end: XYZ::new(1., 1., 0.),
    };
    for plane in [
        Plane {
            origin: XYZ::ZERO,
            normal: XYZ::ZERO,
        },
        Plane {
            origin: XYZ::new(f64::NAN, 0., 0.),
            normal: XYZ::Y,
        },
    ] {
        assert_eq!(
            curve_plane_intersection(&curve, &plane, 1e-8),
            Err(CurveIntersectionError::InvalidInput)
        );
    }
    for tolerance in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(
            curve_plane_intersection(&curve, &Plane::xz(), tolerance),
            Err(CurveIntersectionError::InvalidInput)
        );
    }
}

#[test]
fn native_nurbs_and_tangent_use_original_domains_and_local_type() {
    use rcmg_curve::{IntersectionType, NurbsCurve};
    let nurbs = NurbsCurve::<f64>::new(
        vec![
            XYZ::new(0., -1., 0.),
            XYZ::new(1., 1., 0.),
            XYZ::new(2., 1., 0.),
            XYZ::new(3., -1., 0.),
        ],
        vec![1.; 4],
        vec![2., 2., 2., 2., 5., 5., 5., 5.],
        3,
    );
    let report = curve_plane_intersection(&nurbs, &Plane::xz(), 1e-8).unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    let mut hits = report.intersections;
    hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
    assert_eq!(hits.len(), 2);
    for (hit, root) in hits
        .iter()
        .zip([0.5 - 3.0_f64.sqrt() / 6., 0.5 + 3.0_f64.sqrt() / 6.])
    {
        assert!((hit.t1 - (2. + 3. * root)).abs() < 3e-8);
    }
    let tangent = ParametricCurve::<f64>::Bezier {
        control_points: vec![
            XYZ::new(0., 1., 0.),
            XYZ::new(0.5, -1., 0.),
            XYZ::new(1., 1., 0.),
        ],
    };
    let report = curve_plane_intersection(&tangent, &Plane::xz(), 1e-6).unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    assert_eq!(report.intersections.len(), 1, "{report:?}");
    assert_eq!(report.intersections[0].t1, 0.5);
    assert_eq!(
        report.intersections[0].intersection_type,
        IntersectionType::Tangent
    );
}

#[test]
fn missing_bounds_keep_full_native_domain_even_with_a_real_candidate() {
    use rcmg_curve::{Curve, UnresolvedReason};
    struct External;
    impl Curve<f64> for External {
        fn evaluate(&self, t: f64) -> XYZ<f64> {
            XYZ::new(t, (t - 3.5) * 2., 0.)
        }
        fn derivative(&self, _: f64) -> XYZ<f64> {
            XYZ::new(1., 2., 0.)
        }
        fn tangent(&self, t: f64) -> XYZ<f64> {
            self.derivative(t).normalize()
        }
        fn parameter_range(&self) -> (f64, f64) {
            (2., 5.)
        }
    }
    let report = curve_plane_intersection(&External, &Plane::xz(), 1e-8).unwrap();
    assert!(!report.is_complete_within_tolerance());
    assert_eq!(report.intersections.len(), 1);
    assert_eq!(report.intersections[0].t1, 3.5);
    assert_eq!(report.unresolved[0].ranges, [(2., 5.)]);
    assert_eq!(
        report.unresolved[0].reason,
        UnresolvedReason::MissingConservativeBounds
    );
}

#[test]
fn overlap_and_representability_limits_never_claim_a_finite_complete_root_set() {
    use rcmg_curve::{CurveIntersectionOptions, curve_plane_intersection_with_options};
    let line = ParametricCurve::<f64>::Line {
        start: XYZ::ZERO,
        end: XYZ::X,
    };
    let mut options = CurveIntersectionOptions::<f64, 1>::new(1e-9);
    options.maximum_regions = 8;
    let report = curve_plane_intersection_with_options(&line, &Plane::xz(), options).unwrap();
    assert!(!report.is_complete_within_tolerance());
    assert_eq!(report.visited_regions, 8);
    assert!(!report.unresolved.is_empty());
}

#[test]
fn same_side_near_plane_is_not_an_extra_root_with_tight_requested_tolerance() {
    let tangent = ParametricCurve::<f64>::Bezier {
        control_points: vec![
            XYZ::new(0., 1., 0.),
            XYZ::new(0.5, -1., 0.),
            XYZ::new(1., 1., 0.),
        ],
    };
    let report = curve_plane_intersection(&tangent, &Plane::xz(), 1e-8).unwrap();
    assert_eq!(report.intersections.len(), 1, "{report:?}");
    assert_eq!(report.intersections[0].t1, 0.5);
    // 不把同号近零点当新根。保守细分能完成本解析输入，不能通过删未知域假完成。
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    assert!(report.visited_regions <= 16384);
}
