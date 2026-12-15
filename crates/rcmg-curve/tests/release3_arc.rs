//! 有向弧跨零、优劣弧、接触类型与参数编辑组合验收。长度 m。
use rcmg_core::XYZ;
use rcmg_curve::{CurveEditError, IntersectionType, ParametricCurve as Curve};
use rcmg_geometry::line_incidence::LineParameterDomain::{Infinite, Ray, Segment};

fn right(r: f32, clockwise: bool) -> Curve {
    Curve::CircularArc {
        center: XYZ::ZERO,
        start: -XYZ::Y * r,
        end: XYZ::Y * r,
        normal: XYZ::Z,
        clockwise,
    }
}

#[test]
fn finite_arc_line_domains_tangent_and_transversal_across_scales() {
    for r in [1e-7f32, 1., 1e6] {
        let arc = right(r, false);
        let line = Curve::Line {
            start: XYZ::X * 2. * r,
            end: XYZ::X * 3. * r,
        };
        let tolerance = r * 2e-6;
        for domain in [Segment, Ray] {
            assert!(
                arc.intersections_with_line(&line, domain, tolerance)
                    .unwrap()
                    .intersections
                    .is_empty()
            );
        }
        let hit = arc
            .intersections_with_line(&line, Infinite, tolerance)
            .unwrap();
        assert_eq!(hit.intersections.len(), 1);
        let h = &hit.intersections[0];
        assert!((h.t1 - 0.5).abs() < 2e-6 && (h.t2.unwrap() + 1.).abs() < 2e-6);
        assert_eq!(h.intersection_type, IntersectionType::Transversal);
        let line = Curve::Line {
            start: XYZ::new(r, -2. * r, 0.),
            end: XYZ::new(r, -r, 0.),
        };
        assert!(
            arc.intersections_with_line(&line, Segment, tolerance)
                .unwrap()
                .intersections
                .is_empty()
        );
        let hit = arc.intersections_with_line(&line, Ray, tolerance).unwrap();
        assert_eq!(hit.intersections.len(), 1);
        assert_eq!(
            hit.intersections[0].intersection_type,
            IntersectionType::Tangent
        );
        assert!((hit.intersections[0].t2.unwrap() - 2.).abs() < 2e-6);
        assert!(
            right(r, true)
                .intersections_with_line(&line, Infinite, tolerance)
                .unwrap()
                .intersections
                .is_empty()
        );
    }
}

#[test]
fn major_and_minor_keep_direction_endpoints_and_subdomain() {
    for r in [1e-7f64, 1., 1e10] {
        for clockwise in [false, true] {
            let arc = Curve::CircularArc {
                center: XYZ::ZERO,
                start: -XYZ::Y * r,
                end: XYZ::X * r,
                normal: XYZ::Z,
                clockwise,
            };
            let sub = arc.segment_between(0.1, 0.9).unwrap();
            let (a, b) = arc.split_at(0.3).unwrap();
            for (piece, x, y) in [(&sub, 0.1, 0.9), (&a, 0., 0.3), (&b, 0.3, 1.)] {
                for i in 0..=32 {
                    let t = i as f64 / 32.;
                    let expected = arc.point_at(x + t * (y - x));
                    assert!((piece.point_at(t) - expected).length() < r * 1e-12);
                }
            }
            assert_eq!(a.point_at(1.), b.point_at(0.));
            for t in [0., 1., -0.1, 1.1] {
                assert!(arc.split_at(t).is_err());
            }
        }
    }
}

#[test]
fn degenerate_or_inconsistent_arc_cannot_be_published_as_a_cut() {
    for end in [-XYZ::Y, XYZ::X * 2., XYZ::Z] {
        let mut arc = right(1., false);
        if let Curve::CircularArc { end: e, .. } = &mut arc {
            *e = end;
        }
        assert!(matches!(
            arc.split_at(0.5),
            Err(CurveEditError::DegenerateCurve)
        ));
        assert!(arc.segment_between(0.25, 0.75).is_err());
    }
}

#[test]
fn paired_arcs_use_both_finite_domains_and_preserve_tangency() {
    for r in [1e-6_f32, 1., 1e6] {
        let first = right(r, false);
        let second = |distance: f32, radius: f32, clockwise: bool| {
            let center = XYZ::X * distance;
            Curve::CircularArc {
                center,
                start: center - XYZ::Y * radius,
                end: center + XYZ::Y * radius,
                normal: XYZ::Z,
                clockwise,
            }
        };
        for (distance, radius, clockwise, count) in [
            (r, r, true, 2),
            (r, r, false, 0),
            (2. * r, r, true, 1),
            (0.5 * r, 0.5 * r, false, 1),
            (0.5 * r, 0.5 * r, true, 0),
        ] {
            let other = second(distance, radius, clockwise);
            for (a, b) in [(&first, &other), (&other, &first)] {
                let report = a.intersections_with(b, r * 4e-6).unwrap();
                assert_eq!(
                    report.intersections.len(),
                    count,
                    "{r} {distance} {clockwise} {report:?}"
                );
                for hit in report.intersections {
                    let expected = if count == 1 {
                        IntersectionType::Tangent
                    } else {
                        IntersectionType::Transversal
                    };
                    assert_eq!(hit.intersection_type, expected, "{r} {hit:?}");
                    let x = if count == 1 { r } else { 0.5 * r };
                    assert!((hit.point.x - x).abs() < r * 4e-6);
                }
            }
        }
    }
}
