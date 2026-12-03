//! 原审计的 9 个失败反例和 2 个正控；独立解析期望保持不变。
use rcmg_core::{Vec3, XY, XYZ};
use rcmg_geometry::{
    Capsule, Cone, Cylinder, Ellipse2, Point3, Sphere, Triangle3, distance, projection,
};

fn near(actual: f32, expected: f32, tolerance: f32) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= tolerance,
        "actual={actual:?}, expected={expected:?}, tolerance={tolerance:?}"
    );
}

#[test]
fn short_segment_endpoint_has_zero_distance_3d() {
    let end = XYZ::new(1e-6, 0.0, 0.0);
    near(distance::point_to_segment(end, XYZ::ZERO, end), 0.0, 1e-12);
}

#[test]
fn short_segment_endpoint_has_zero_distance_2d() {
    let end = XY::new(1e-6, 0.0);
    near(
        distance::point_to_segment_2d(end, XY::new(0.0, 0.0), end),
        0.0,
        1e-12,
    );
}

#[test]
fn small_nondegenerate_triangle_contains_its_interior_point() {
    let tri = Triangle3::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1e-4, 0.0, 0.0),
        Point3::new(0.0, 1e-4, 0.0),
    );
    near(
        distance::point_to_triangle(XYZ::new(1e-5, 1e-5, 0.0), &tri),
        0.0,
        1e-10,
    );
}

fn cylinder() -> Cylinder {
    Cylinder::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        1.0,
        2.0,
    )
}

#[test]
fn cylinder_corner_distance_uses_radial_and_axial_components_once() {
    near(
        distance::point_to_cylinder(XYZ::new(2.0, 3.0, 0.0), &cylinder()),
        2.0_f32.sqrt(),
        1e-6,
    );
}

#[test]
fn cylinder_projection_stays_on_the_finite_cylinder() {
    let p = projection::project_point_to_cylinder(XYZ::new(2.0, 3.0, 0.0), &cylinder());
    near((p - XYZ::new(1.0, 2.0, 0.0)).length(), 0.0, 1e-6);
}

#[test]
fn cone_distance_is_perpendicular_to_the_sloped_side() {
    let cone = Cone::new(XYZ::ZERO, 1.0, 1.0);
    near(
        distance::point_to_cone(XYZ::new(1.0, 0.5, 0.0), &cone),
        0.5 / 2.0_f32.sqrt(),
        1e-6,
    );
}

#[test]
fn capsule_axis_reference_returns_a_real_surface_point_for_any_axis() {
    let capsule = Capsule::new(XYZ::ZERO, XYZ::new(4.0, 0.0, 0.0), 1.0);
    let p = capsule.closest_point_on_surface(XYZ::new(2.0, 0.0, 0.0));
    near(capsule.signed_distance(p), 0.0, 1e-6);
}

#[test]
fn line_projection_is_invariant_to_direction_scale() {
    let p = projection::project_point_to_line(
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::ZERO,
        XYZ::new(2.0, 0.0, 0.0),
    );
    near((p - XYZ::new(1.0, 0.0, 0.0)).length(), 0.0, 1e-6);
}

#[test]
fn sphere_center_projection_returns_a_real_surface_point() {
    let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0);
    let p = projection::project_point_to_sphere(XYZ::ZERO, &sphere);
    near(p.length(), 2.0, 1e-6);
}

#[test]
fn rotated_ellipse_bounds_match_independent_axis_extrema() {
    let ellipse = Ellipse2::new(XY::new(1.0, -2.0), 3.0, 1.0, core::f32::consts::FRAC_PI_4);
    let (min, max) = ellipse.bounding_box();
    near(max.x - 1.0, 5.0_f32.sqrt(), 1e-6);
    near(-2.0 - min.y, 5.0_f32.sqrt(), 1e-6);
}

#[test]
fn existing_segment_pair_handles_the_short_segment_without_collapsing_it() {
    let end = XYZ::new(1e-6, 0.0, 0.0);
    near(
        rcmg_geometry::segment_pair::closest_segment_pair(XYZ::ZERO, end, end, end)
            .squared_distance,
        0.0,
        1e-20,
    );
}
