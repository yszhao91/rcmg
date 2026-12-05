//! 精确端点、退化策略与原类型二维盒度量的解析验证。
use rcmg_geometry::{Box2, Point2, Segment2};

#[test]
fn squared_distance_projects_to_closed_segment_and_retains_endpoint() {
    let segment = Segment2::new(Point2::new(-1e8_f32, 0.), Point2::new(1., 0.));
    assert_eq!(segment.distance_squared_to_point(&segment.end), 0.);
    assert_eq!(segment.distance_squared_to_point(&Point2::new(2., 0.)), 1.);
    let axis = Segment2::new(Point2::new(0_f64, 0.), Point2::new(4., 0.));
    assert_eq!(axis.distance_squared_to_point(&Point2::new(2., 3.)), 9.);
    assert_eq!(axis.distance_squared_to_point(&Point2::new(5., 3.)), 10.);
}

#[test]
fn explicit_squared_floor_preserves_legacy_point_collapse_without_changing_default() {
    let segment = Segment2::new(Point2::new(0_f32, 0.), Point2::new(1e-4, 0.));
    assert_eq!(segment.distance_squared_to_point(&segment.end), 0.);
    assert_eq!(
        segment.distance_squared_to_point_with_degeneracy(&segment.end, f32::EPSILON),
        1e-4_f32 * 1e-4
    );
    let zero = Segment2::new(Point2::new(2_f64, 3.), Point2::new(2., 3.));
    assert_eq!(zero.distance_squared_to_point(&Point2::new(5., 7.)), 25.);
}

#[test]
fn box_distance_uses_original_2d_bounds_including_boundary_and_f64_coordinates() {
    let bounds = Box2::new(Point2::new(1e8_f64, 0.), Point2::new(1e8 + 2., 3.));
    assert_eq!(bounds.distance_squared_to_point(&bounds.max), 0.);
    assert_eq!(
        bounds.distance_squared_to_point(&Point2::new(1e8 - 3., 7.)),
        25.
    );
    let tiny = Point2::new(1e8 - 0.0001, 1.);
    let delta = 1e8 - tiny.x();
    assert_eq!(bounds.distance_squared_to_point(&tiny), delta * delta);
}
