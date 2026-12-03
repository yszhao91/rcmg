//! 使用解析截面校验共享环面核，避免把另一个求根器当 oracle。

use rcmg_core::XYZ;
use rcmg_geometry::{
    Ray,
    ray_torus::{TorusIntersectionError, TorusIntersectionOptions, torus_line_intersections},
};

fn roots(origin: XYZ<f32>, direction: XYZ<f32>) -> Vec<f32> {
    torus_line_intersections(
        &Ray { origin, direction },
        XYZ::ZERO,
        XYZ::Y,
        2.0,
        0.5,
        TorusIntersectionOptions::default(),
    )
    .unwrap()
}

fn assert_roots(actual: &[f32], expected: &[f32], tolerance: f32) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "实际 {actual:?}，预期 {expected:?}"
    );
    for (actual, expected) in actual.iter().zip(expected) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "实际 {actual}，预期 {expected}"
        );
    }
}

#[test]
fn radial_cross_section_returns_four_sorted_roots() {
    assert_roots(
        &roots(XYZ::new(3.0, 0.0, 0.0), -XYZ::X),
        &[0.5, 1.5, 4.5, 5.5],
        1e-6,
    );
    assert_roots(
        &roots(XYZ::new(2.0, 0.0, 0.0), XYZ::X),
        &[-4.5, -3.5, -0.5, 0.5],
        1e-6,
    );
}

#[test]
fn axial_and_tangent_cross_sections_keep_all_distinct_hits() {
    assert_roots(&roots(XYZ::new(2.0, 1.0, 0.0), -XYZ::Y), &[0.5, 1.5], 1e-6);
    assert_roots(&roots(XYZ::new(3.0, 0.5, 0.0), -XYZ::X), &[1.0, 5.0], 1e-6);
    assert_roots(&roots(XYZ::new(2.5, 1.0, 0.0), -XYZ::Y), &[1.0], 1e-6);
}

#[test]
fn nonunit_direction_preserves_original_parameter_units() {
    assert_roots(
        &roots(XYZ::new(3.0, 0.0, 0.0), -XYZ::X * 2.0),
        &[0.25, 0.75, 2.25, 2.75],
        1e-6,
    );
}

#[test]
fn translated_rotated_and_scaled_inputs_preserve_cross_section() {
    for scale in [1.0_f32 / 1024.0, 1.0, 1_048_576.0] {
        let center = XYZ::new(8.0, -4.0, 16.0) * scale;
        let actual = torus_line_intersections(
            &Ray {
                origin: center + XYZ::Y * (3.0 * scale),
                direction: -XYZ::Y,
            },
            center,
            XYZ::X * 5.0,
            2.0 * scale,
            0.5 * scale,
            TorusIntersectionOptions {
                geometric_tolerance: f64::from(scale) * 1e-6,
                parameter_tolerance: f64::from(scale) * 1e-6,
                ..Default::default()
            },
        )
        .unwrap();
        assert_roots(
            &actual,
            &[0.5 * scale, 1.5 * scale, 4.5 * scale, 5.5 * scale],
            scale * 1e-6,
        );
    }
}

#[test]
fn negative_only_hits_and_true_misses_remain_distinct() {
    assert_roots(
        &roots(XYZ::new(3.0, 0.0, 0.0), XYZ::X),
        &[-5.5, -4.5, -1.5, -0.5],
        1e-6,
    );
    assert!(roots(XYZ::new(3.0, 0.75, 0.0), -XYZ::X).is_empty());
    assert!(roots(XYZ::new(0.0, 1.0, 0.0), -XYZ::Y).is_empty());
}

#[test]
fn boundary_origin_keeps_zero_and_other_roots() {
    assert_roots(
        &roots(XYZ::new(2.5, 0.0, 0.0), -XYZ::X),
        &[0.0, 1.0, 4.0, 5.0],
        1e-6,
    );
}

#[test]
fn invalid_input_and_budget_exhaustion_are_not_misses() {
    let mut ray = Ray {
        origin: XYZ::new(3.0, 0.0, 0.0),
        direction: -XYZ::X,
    };
    let query =
        |ray: &Ray, options| torus_line_intersections(ray, XYZ::ZERO, XYZ::Y, 2.0, 0.5, options);
    assert_eq!(
        query(
            &ray,
            TorusIntersectionOptions {
                max_subdivisions: 1,
                ..Default::default()
            }
        ),
        Err(TorusIntersectionError::SubdivisionLimit)
    );
    assert_eq!(
        query(
            &ray,
            TorusIntersectionOptions {
                geometric_tolerance: 0.0,
                ..Default::default()
            }
        ),
        Err(TorusIntersectionError::InvalidOptions)
    );
    ray.direction = XYZ::ZERO;
    assert_eq!(
        query(&ray, TorusIntersectionOptions::default()),
        Err(TorusIntersectionError::InvalidRay)
    );
}

#[test]
fn horn_and_spindle_keep_implicit_support_surface_branches() {
    let ray = Ray {
        origin: XYZ::new(4.0, 0.0, 0.0),
        direction: -XYZ::X,
    };
    for (minor, expected) in [(1.0, vec![2.0, 4.0, 6.0]), (2.0, vec![1.0, 3.0, 5.0, 7.0])] {
        let actual = torus_line_intersections(
            &ray,
            XYZ::ZERO,
            XYZ::Y,
            1.0,
            minor,
            TorusIntersectionOptions::default(),
        )
        .unwrap();
        assert_roots(&actual, &expected, 1e-6);
    }
}
