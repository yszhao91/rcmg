//! 旧二维查询的真实原始尺度回归；API迁移时保留同一几何与精度要求。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
fn line(a: [f32; 3], b: [f32; 3]) -> ParametricCurve {
    ParametricCurve::Line {
        start: XYZ::new(a[0], a[1], a[2]),
        end: XYZ::new(b[0], b[1], b[2]),
    }
}
#[test]
fn planar_crossing_lines_cannot_disappear_at_valid_small_author_scale() {
    for scale in [1e-12_f32, 1e-6, 1., 1e12] {
        let a = ParametricCurve::Line {
            start: XYZ::new(-scale, 0., 0.),
            end: XYZ::new(scale, 0., 0.),
        };
        let b = ParametricCurve::Line {
            start: XYZ::new(0., -scale, 0.),
            end: XYZ::new(0., scale, 0.),
        };
        let hits = a.intersections_with(&b, scale * 1e-5).unwrap();
        assert!(hits.is_complete_within_tolerance());
        let hits = hits.intersections;
        assert_eq!(hits.len(), 1, "合法原尺度{scale}相交不能返回空候选");
        assert!(hits[0].point.x.abs() <= scale * 1e-5 && hits[0].point.y.abs() <= scale * 1e-5);
        assert!((hits[0].t1 - 0.5).abs() < 1e-6);
        assert!((hits[0].t2.unwrap() - 0.5).abs() < 1e-6);
    }
}

#[test]
fn planar_pair_projects_xy_but_rejects_nonfinite_original_z() {
    let a = line([-1., 0., 8.], [1., 0., 8.]);
    let b = line([0., -1., -20.], [0., 1., -20.]);
    let report = a.intersections_with(&b, 1e-5).unwrap();
    assert!(report.is_complete_within_tolerance());
    assert_eq!(report.intersections[0].point, XYZ::ZERO);
    let invalid = line([0., -1., f32::NAN], [0., 1., 0.]);
    assert_eq!(
        a.intersections_with(&invalid, 1e-5),
        Err(rcmg_curve::CurveIntersectionError::InvalidInput)
    );
    let projected = ParametricCurve::Bezier {
        control_points: alloc_points(),
    };
    let report = a.intersections_with(&projected, 1e-5).unwrap();
    assert!(!report.is_complete_within_tolerance());
    assert_eq!(report.intersections.len(), 1);
    assert_eq!(report.intersections[0].point.z, 0.);
}
fn alloc_points() -> Vec<XYZ<f32>> {
    vec![XYZ::new(0., -1., 40.), XYZ::new(0., 1., 50.)]
}

#[test]
fn invalid_tolerances_never_turn_into_an_empty_success() {
    let a = line([-1., 0., 0.], [1., 0., 0.]);
    let b = line([0., -1., 0.], [0., 1., 0.]);
    for tolerance in [0., -1., f32::NAN, f32::INFINITY] {
        assert_eq!(
            a.intersections_with(&b, tolerance),
            Err(rcmg_curve::CurveIntersectionError::InvalidInput)
        );
    }
}

#[test]
fn empty_samples_are_not_disjoint_and_constant_xy_is_not_invalid_input() {
    let a = ParametricCurve::Bezier {
        control_points: vec![XYZ::ZERO, XYZ::X],
    };
    let b = ParametricCurve::Bezier {
        control_points: vec![XYZ::Y, XYZ::X + XYZ::Y],
    };
    let report = a.intersections_with(&b, 1e-5).unwrap();
    assert!(report.intersections.is_empty());
    assert!(!report.is_complete_within_tolerance());
    assert_eq!(report.unresolved[0].ranges, [(0., 1.); 2]);
    let constant = line([0.; 3], [0., 0., 1.]);
    let report = constant.intersections_with(&constant, 1e-5).unwrap();
    assert!(!report.is_complete_within_tolerance());
}

#[test]
fn requested_precision_can_exceed_the_native_point_storage_without_a_fake_hit() {
    let a = line([0.; 3], [1., 0., 0.]);
    let b = line([0., 1., 0.], [1., -2., 0.]);
    let report = a.intersections_with(&b, 1e-12).unwrap();
    assert!(report.intersections.is_empty());
    assert_eq!(
        report.unresolved[0].reason,
        rcmg_curve::UnresolvedReason::ParameterResolution
    );
    let report = a.intersections_with(&b, 1e-5).unwrap();
    assert!(report.is_complete_within_tolerance());
    assert_eq!(report.intersections.len(), 1);
}

#[test]
fn projected_circle_keeps_both_analytic_candidates_at_a_different_z() {
    let circle = ParametricCurve::Circle {
        center: XYZ::new(0., 0., 100.),
        rim: XYZ::new(1., 0., 100.),
        normal: XYZ::Z,
    };
    let cut = line([-2., 0., -20.], [2., 0., -20.]);
    let report = circle.intersections_with(&cut, 1e-5).unwrap();
    assert_eq!(report.intersections.len(), 2, "{report:?}");
    assert!(!report.is_complete_within_tolerance());
    for point in report.intersections {
        assert!(point.point.y.abs() < 1e-5);
        assert_eq!(point.point.z, 0.);
        assert!((point.point.x.abs() - 1.).abs() < 1e-5);
    }
}
