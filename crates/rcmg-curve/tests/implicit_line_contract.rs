//! 原隐式直线入口的真实尺度回归；不以放大输入/容差绕过失败。
use rcmg_core::XYZ;
use rcmg_curve::{CurveIntersectionError, ParametricCurve};
use rcmg_geometry::line_incidence::LineParameterDomain;

#[test]
fn tiny_implicit_direction_still_intersects_original_curve() {
    for scale in [1e-12_f32, 1., 1e12] {
        let curve = ParametricCurve::Line {
            start: XYZ::new(-scale, 0., 7.),
            end: XYZ::new(scale, 0., 9.),
        };
        let hits = curve
            .intersections_with_line(
                &ParametricCurve::Line {
                    start: XYZ::new(0., -scale, 12.),
                    end: XYZ::new(0., 0., 12.),
                },
                LineParameterDomain::Ray,
                scale * 1e-5,
            )
            .unwrap()
            .intersections;
        assert_eq!(hits.len(), 1, "scale={scale}: {hits:?}");
        assert!((hits[0].t1 - 0.5).abs() <= 1e-5);
        assert!((hits[0].t2.unwrap() - 1.).abs() <= 1e-5);
        assert_eq!(hits[0].point.z, 0.);
    }
}

fn line(a: [f32; 2], b: [f32; 2]) -> ParametricCurve {
    ParametricCurve::Line {
        start: XYZ::new(a[0], a[1], 0.),
        end: XYZ::new(b[0], b[1], 0.),
    }
}
#[test]
fn invalid_line_and_tolerance_are_typed_errors_not_empty_lists() {
    let curve = line([-1., 0.], [1., 0.]);
    let vertical = line([0., -1.], [0., 1.]);
    for tolerance in [0., -1., f32::NAN, f32::INFINITY] {
        assert_eq!(
            curve.intersections_with_line(&vertical, LineParameterDomain::Infinite, tolerance),
            Err(CurveIntersectionError::InvalidInput)
        );
    }
    assert_eq!(
        curve.intersections_with_line(&line([0., 0.], [0., 0.]), LineParameterDomain::Ray, 1e-5),
        Err(CurveIntersectionError::InvalidInput)
    );
}
#[test]
fn overlap_boundaries_are_not_complete_discrete_intersections() {
    let result = line([0., 0.], [4., 0.])
        .intersections_with_line(&line([2., 0.], [3., 0.]), LineParameterDomain::Ray, 1e-5)
        .unwrap();
    assert!(!result.is_complete_within_tolerance());
    assert_eq!(result.intersections.len(), 2);
    assert_eq!(
        result
            .intersections
            .iter()
            .map(|p| p.t1)
            .collect::<Vec<_>>(),
        [0.5, 1.]
    );
    assert_eq!(
        result
            .intersections
            .iter()
            .map(|p| p.t2.unwrap())
            .collect::<Vec<_>>(),
        [0., 2.]
    );
}
#[test]
fn bezier_two_roots_and_ray_domain_use_common_search_without_claiming_root_count() {
    let curve = ParametricCurve::Bezier {
        control_points: vec![
            XYZ::new(-1., 1., 2.),
            XYZ::new(0., -2., 3.),
            XYZ::new(1., 1., 4.),
        ],
    };
    let horizontal = line([0., 0.], [1., 0.]);
    let full = curve
        .intersections_with_line(&horizontal, LineParameterDomain::Infinite, 1e-5)
        .unwrap();
    assert!(!full.is_complete_within_tolerance());
    assert_eq!(full.intersections.len(), 2, "{full:?}");
    for (hit, t) in full
        .intersections
        .iter()
        .zip([(3. - 3_f32.sqrt()) / 6., (3. + 3_f32.sqrt()) / 6.])
    {
        assert!((hit.t1 - t).abs() < 1e-5);
        assert!(hit.point.y.abs() < 1e-5);
        assert_eq!(hit.point.z, 0.);
    }
    let ray = curve
        .intersections_with_line(&horizontal, LineParameterDomain::Ray, 1e-5)
        .unwrap();
    assert_eq!(ray.intersections.len(), 1);
    assert!(ray.intersections[0].t1 > 0.5);
    assert_eq!(ray.unresolved[0].ranges, [(0., 1.)]);
}
#[test]
fn analytic_circle_keeps_both_candidates_and_finite_curve_parameter_domain() {
    let curve = ParametricCurve::Circle {
        center: XYZ::new(0., 0., 3.),
        rim: XYZ::new(1., 0., 3.),
        normal: XYZ::new(0., 0., 1.),
    };
    let result = curve
        .intersections_with_line(
            &line([0., -2.], [0., 2.]),
            LineParameterDomain::Infinite,
            1e-5,
        )
        .unwrap();
    assert_eq!(result.intersections.len(), 2, "{result:?}");
    assert!(!result.is_complete_within_tolerance());
    assert!(
        result
            .intersections
            .iter()
            .all(|p| p.point.x.abs() < 1e-5 && (p.point.y.abs() - 1.).abs() < 1e-5)
    );
    assert_eq!(result.unresolved[0].ranges, [curve.domain()]);
}

#[test]
fn analytic_circle_closing_seam_is_one_spatial_hit_not_two_roots() {
    let curve = ParametricCurve::Circle {
        center: XYZ::new(0., 0., 0.),
        rim: XYZ::new(1., 0., 0.),
        normal: XYZ::new(0., 0., 1.),
    };
    let result = curve
        .intersections_with_line(
            &line([0., 0.], [1., 0.]),
            LineParameterDomain::Infinite,
            1e-5,
        )
        .unwrap();
    assert_eq!(result.intersections.len(), 2, "{result:?}");
}

#[test]
fn collinear_endpoint_contact_uses_the_existing_line_contact_class() {
    let result = line([0., 0.], [1., 0.])
        .intersections_with_line(&line([1., 0.], [2., 0.]), LineParameterDomain::Ray, 1e-5)
        .unwrap();
    assert!(result.is_complete_within_tolerance());
    assert_eq!(result.intersections.len(), 1);
    assert_eq!(
        result.intersections[0].intersection_type,
        rcmg_curve::IntersectionType::Tangent
    );
}
