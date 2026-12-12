//! 原生自交必须遵守请求的m误差，不能把小尺度容差抬到世界阈值。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

#[test]
fn invalid_tolerance_must_not_generate_self_intersection_candidates() {
    let p = |x, y| XYZ::new(x, y, 0.);
    let curve = ParametricCurve::Bezier {
        control_points: vec![p(0., 0.), p(13., 3.), p(0., 3.), p(9., 0.)],
    };
    for tolerance in [0., -1., f32::NAN, f32::INFINITY] {
        assert_eq!(
            curve.self_intersections(tolerance),
            Err(rcmg_curve::CurveIntersectionError::InvalidInput),
            "invalid tolerance={tolerance}"
        );
    }
}

#[test]
fn known_self_crossing_respects_requested_tolerance_at_each_world_scale() {
    for scale in [1e-12_f32, 1., 1e12] {
        let p = |x, y| XYZ::new(x * scale, y * scale, 0.);
        // Bx=39t-78t²+48t³，By=9t(1-t)，1/4和3/4恰在同点。
        let curve = ParametricCurve::Bezier {
            control_points: vec![p(0., 0.), p(13., 3.), p(0., 3.), p(9., 0.)],
        };
        let tolerance = scale * 1e-6;
        let hits = curve.self_intersections(tolerance).unwrap().intersections;
        assert!(
            hits.iter().any(|hit| {
                let residual = curve.point_at(hit.t1) - curve.point_at(hit.t2.unwrap());
                (hit.t1 - 0.25).abs() <= 1e-4
                    && (hit.t2.unwrap() - 0.75).abs() <= 1e-4
                    && f64::from(residual.x).hypot(f64::from(residual.y)) <= f64::from(tolerance)
            }),
            "scale={scale:e}, requested={tolerance:e}, hits={hits:?}"
        );
    }
}

#[test]
fn xy_self_query_keeps_projected_crossing_even_when_z_is_strictly_monotone() {
    let p = |x, y, z| XYZ::new(x, y, z);
    let curve = ParametricCurve::Bezier {
        control_points: vec![p(0., 0., 0.), p(13., 3., 1.), p(0., 3., 2.), p(9., 0., 3.)],
    };
    let report = curve.self_intersections(1e-5).unwrap();
    assert!(!report.is_complete_within_tolerance());
    assert!(
        report
            .intersections
            .iter()
            .any(|h| (h.t1 - 0.25).abs() < 1e-4 && (h.t2.unwrap() - 0.75).abs() < 1e-4)
    );
    assert!(report.intersections.iter().all(|h| h.point.z == 0.));
}

#[test]
fn malformed_source_rejects_before_domain_indexing_and_unknown_does_not_mean_disjoint() {
    let bad = ParametricCurve::BSpline {
        degree: 3,
        control_points: vec![],
        knots: vec![],
        weights: vec![],
        closed: false,
    };
    assert_eq!(
        bad.self_intersections(1e-5),
        Err(rcmg_curve::CurveIntersectionError::InvalidInput)
    );
    let constant_xy = ParametricCurve::Line {
        start: XYZ::new(0., 0., 0.),
        end: XYZ::new(0., 0., 1.),
    };
    let report = constant_xy.self_intersections(1e-5).unwrap();
    assert!(report.intersections.is_empty());
    assert!(!report.is_complete_within_tolerance());
    assert_eq!(
        report.unresolved[0].reason,
        rcmg_curve::UnresolvedReason::SelfIntersectionCoverage
    );
    let monotone = ParametricCurve::Line {
        start: XYZ::new(0., 0., 0.),
        end: XYZ::new(1e-12, 0., 0.),
    };
    let report = monotone.self_intersections(1e-18).unwrap();
    assert!(report.intersections.is_empty() && report.is_complete_within_tolerance());
}
