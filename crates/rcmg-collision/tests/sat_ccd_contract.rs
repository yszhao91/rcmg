//! 原独立反例及解析性质：检验实际分离位移与首次接触，而非仅布尔命中。
use rcmg_collision::{Polygon2D, Rectangle, SAT, sphere_sphere_ccd};
use rcmg_core::XYZ;

fn square(center: XYZ<f32>, half: f32) -> Polygon2D {
    Rectangle::new(center, XYZ::new(half, half, 0.0)).to_polygon()
}

fn translated(polygon: &Polygon2D, delta: XYZ<f32>) -> Polygon2D {
    Polygon2D::new(polygon.vertices.iter().map(|p| *p + delta).collect())
}

#[test]
fn contained_square_requires_three_units_of_separating_translation() {
    let outer = square(XYZ::ZERO, 2.0);
    let inner = square(XYZ::ZERO, 1.0);
    let result = SAT::intersects_2d(&outer, &inner);
    assert!(result.intersects);
    assert!((result.depth - 3.0).abs() < 1e-6, "{result:?}");
    assert!((result.mtv.length() - 3.0).abs() < 1e-6);
    assert_eq!(
        SAT::intersects_2d(&translated(&outer, result.mtv), &inner).depth,
        0.0
    );
}

#[test]
fn nested_asymmetric_mtv_separates_the_first_operand_in_both_orders() {
    let outer = square(XYZ::ZERO, 2.0);
    let inner = square(XYZ::new(0.5, 0.0, 0.0), 1.0);
    for (a, b, expected_x) in [(&outer, &inner, -2.5), (&inner, &outer, 2.5)] {
        let result = SAT::intersects_2d(a, b);
        assert_eq!(result.depth, 2.5);
        assert_eq!(result.mtv, XYZ::new(expected_x, 0.0, 0.0));
        assert!(SAT::intersects_2d(&translated(a, result.mtv * 0.99), b).depth > 0.0);
        assert_eq!(SAT::intersects_2d(&translated(a, result.mtv), b).depth, 0.0);
        assert!(!SAT::intersects_2d(&translated(a, result.mtv * 1.01), b).intersects);
    }
}

#[test]
fn sat_nesting_is_invariant_under_rotation_translation_scale_and_winding() {
    for scale in [0.01, 1.0, 128.0] {
        for reversed in [false, true] {
            let transform = |polygon: Polygon2D| {
                let (sin, cos) = 0.37_f32.sin_cos();
                let mut points: Vec<_> = polygon
                    .vertices
                    .into_iter()
                    .map(|p| {
                        XYZ::new(
                            (p.x * cos - p.y * sin + 7.0) * scale,
                            (p.x * sin + p.y * cos - 5.0) * scale,
                            0.0,
                        )
                    })
                    .collect();
                if reversed {
                    points.reverse();
                }
                Polygon2D::new(points)
            };
            let outer = transform(square(XYZ::ZERO, 2.0));
            let inner = transform(square(XYZ::new(0.5, 0.0, 0.0), 1.0));
            let result = SAT::intersects_2d(&outer, &inner);
            assert!((result.depth - 2.5 * scale).abs() < 1e-5 * scale);
            assert!(!SAT::intersects_2d(&translated(&outer, result.mtv * 1.01), &inner).intersects);
        }
    }
}

#[test]
fn sat_partial_overlap_contact_and_separation_keep_their_contract() {
    let a = square(XYZ::ZERO, 1.0);
    for (x, depth, intersects) in [(1.5, 0.5, true), (2.0, 0.0, true), (2.25, 0.0, false)] {
        let result = SAT::intersects_2d(&a, &square(XYZ::new(x, 0.0, 0.0), 1.0));
        assert_eq!(result.intersects, intersects);
        assert_eq!(result.depth, depth);
        assert_eq!(result.mtv, XYZ::new(-depth, 0.0, 0.0));
    }
}

#[test]
fn moving_spheres_already_overlapping_must_report_initial_contact() {
    let result = sphere_sphere_ccd(
        XYZ::ZERO,
        XYZ::new(-1.0, 0.0, 0.0),
        1.0,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::ZERO,
        1.0,
    );
    assert!(result.has_collision);
    assert_eq!(result.toi, 0.0, "{result:?}");
}

#[test]
fn initial_contact_precedes_any_approaching_separating_or_shared_motion() {
    for separation in [1.0, 2.0] {
        for (vx_a, vx_b) in [(-1.0, 0.0), (1.0, 0.0), (0.0, 0.0), (3.0, 3.0)] {
            let result = sphere_sphere_ccd(
                XYZ::ZERO,
                XYZ::new(vx_a, 0.0, 0.0),
                1.0,
                XYZ::new(separation, 0.0, 0.0),
                XYZ::new(vx_b, 0.0, 0.0),
                1.0,
            );
            assert!(result.has_collision);
            assert_eq!(result.toi, 0.0);
            assert_eq!(result.contact_normal, XYZ::new(1.0, 0.0, 0.0));
            assert_eq!(result.contact_point, XYZ::new(1.0, 0.0, 0.0));
        }
    }
}

#[test]
fn coincident_initial_spheres_have_a_finite_unit_normal() {
    for radius in [0.0, 1.0, 1e-20, 1e20] {
        let result = sphere_sphere_ccd(
            XYZ::ZERO,
            XYZ::ZERO,
            radius,
            XYZ::ZERO,
            XYZ::new(1.0, 0.0, 0.0),
            radius,
        );
        assert!(result.has_collision);
        assert_eq!(result.toi, 0.0);
        assert_eq!(result.contact_normal, XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(result.contact_point, XYZ::new(radius, 0.0, 0.0));
    }
}

#[test]
fn first_future_contact_and_misses_are_preserved_at_different_scales() {
    for scale in [1e-4, 1.0, 1e4] {
        let result = sphere_sphere_ccd(
            XYZ::ZERO,
            XYZ::new(2.0 * scale, 0.0, 0.0),
            scale,
            XYZ::new(3.0 * scale, 0.0, 0.0),
            XYZ::ZERO,
            scale,
        );
        assert!(result.has_collision, "scale={scale}");
        assert!((result.toi - 0.5).abs() < 1e-5, "{result:?}");
        let miss = sphere_sphere_ccd(
            XYZ::ZERO,
            XYZ::new(-scale, 0.0, 0.0),
            scale,
            XYZ::new(3.0 * scale, 0.0, 0.0),
            XYZ::ZERO,
            scale,
        );
        assert!(!miss.has_collision);
    }
}

#[test]
fn zero_radius_spheres_meeting_later_have_a_finite_unit_normal() {
    // 两点 x_A=2t、x_B=1 在 t=1/2 相遇；此时法向不唯一，不能发布 NaN。
    let result = sphere_sphere_ccd(
        XYZ::ZERO,
        XYZ::new(2.0, 0.0, 0.0),
        0.0,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::ZERO,
        0.0,
    );
    assert!(result.has_collision);
    assert_eq!(result.toi, 0.5);
    assert_eq!(result.contact_point, XYZ::new(1.0, 0.0, 0.0));
    assert_eq!(result.contact_normal, XYZ::new(1.0, 0.0, 0.0));
    assert_eq!(result.contact_normal.length(), 1.0);
}
