use super::*;
use rcmg_core::XYZ;

#[test]
fn direction_normalization_handles_extremes_and_rejects_zero() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::new(1.0e300, 0.0, 0.0)).unwrap();
    assert_eq!(ray.direction(), XYZ::new(1.0, 0.0, 0.0));
    let tiny = Ray3::new(XYZ::ZERO, XYZ::new(1.0e-300, 0.0, 0.0)).unwrap();
    assert_eq!(tiny.direction(), XYZ::new(1.0, 0.0, 0.0));
    assert_eq!(
        Ray3::new(XYZ::ZERO, XYZ::ZERO),
        Err(RayError::ZeroDirection)
    );
    assert_eq!(
        Ray3::new(XYZ::new(f64::INFINITY, 0.0, 0.0), XYZ::X),
        Err(RayError::NonFiniteInput)
    );
}

#[test]
fn sphere_intersection_uses_closest_point_and_returns_nearest_forward_surface() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    let hit = ray_sphere(&ray, XYZ::new(0.0, 0.0, 5.0), 1.0)
        .unwrap()
        .unwrap();
    assert_eq!(hit.distance, 4.0);
    assert_eq!(hit.point, XYZ::new(0.0, 0.0, 4.0));
    let inside = Ray3::new(XYZ::new(0.0, 0.0, 5.0), XYZ::Z).unwrap();
    assert_eq!(
        ray_sphere(&inside, XYZ::new(0.0, 0.0, 5.0), 1.0)
            .unwrap()
            .unwrap()
            .distance,
        1.0
    );
    assert!(
        ray_sphere(&ray, XYZ::new(2.0, 0.0, 5.0), 1.0)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        ray_sphere(&ray, XYZ::new(0.0, 0.0, 5.0), 0.0)
            .unwrap()
            .unwrap()
            .distance,
        5.0
    );
}

#[test]
fn aabb_parallel_boundary_and_inside_cases_have_defined_distances() {
    let box_min = XYZ::new(-1.0, -1.0, -1.0);
    let box_max = XYZ::new(1.0, 1.0, 1.0);
    let boundary = Ray3::new(XYZ::new(-1.0, 0.0, -3.0), XYZ::Z).unwrap();
    assert_eq!(
        ray_aabb(&boundary, box_min, box_max)
            .unwrap()
            .unwrap()
            .distance,
        2.0
    );
    let outside = Ray3::new(XYZ::new(-2.0, 0.0, -3.0), XYZ::Z).unwrap();
    assert!(ray_aabb(&outside, box_min, box_max).unwrap().is_none());
    let inside = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    assert_eq!(
        ray_aabb(&inside, box_min, box_max)
            .unwrap()
            .unwrap()
            .distance,
        1.0
    );
    assert_eq!(
        ray_aabb(&inside, XYZ::ONE, XYZ::new(-1.0, 1.0, 1.0)),
        Err(RayError::InvalidBounds)
    );
}

#[test]
fn shared_triangle_edge_is_accepted_from_both_sides_with_barycentrics() {
    let ray = Ray3::new(XYZ::new(0.5, 0.5, 0.0), XYZ::Z).unwrap();
    let first = ray_triangle(
        &ray,
        XYZ::new(0.0, 0.0, 5.0),
        XYZ::new(1.0, 0.0, 5.0),
        XYZ::new(1.0, 1.0, 5.0),
    )
    .unwrap()
    .unwrap();
    let second = ray_triangle(
        &ray,
        XYZ::new(0.0, 0.0, 5.0),
        XYZ::new(1.0, 1.0, 5.0),
        XYZ::new(0.0, 1.0, 5.0),
    )
    .unwrap()
    .unwrap();
    assert_eq!(first.distance, 5.0);
    assert_eq!(second.distance, 5.0);
    assert_eq!(first.point, XYZ::new(0.5, 0.5, 5.0));
    assert_eq!(first.barycentric, Some([0.5, 0.0, 0.5]));
    assert_eq!(second.barycentric, Some([0.5, 0.5, 0.0]));
}

#[test]
fn plane_and_triangle_misses_and_degenerate_input_are_explicit() {
    let ray = Ray3::new(XYZ::ZERO, XYZ::Z).unwrap();
    assert!(
        ray_plane(&ray, XYZ::new(0.0, 0.0, 3.0), XYZ::Z)
            .unwrap()
            .is_some()
    );
    assert!(
        ray_plane(&ray, XYZ::new(0.0, 0.0, -3.0), XYZ::Z)
            .unwrap()
            .is_none()
    );
    assert!(ray_plane(&ray, XYZ::ZERO, XYZ::ZERO).is_err());
    assert!(
        ray_triangle(
            &ray,
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(2.0, 0.0, 1.0),
        )
        .unwrap()
        .is_none()
    );
}
