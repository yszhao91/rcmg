//! 仅用既有公开 API，可在修复前原库运行以保留真实红测及正确控制。
use rcmg_core::XYZ;
use rcmg_geometry::{Point3, Segment3, distance, projection};

fn segments() -> (Segment3, Segment3) {
    (
        Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)),
        Segment3::new(Point3::new(0.5, 1.0, 0.0), Point3::new(2.0, 2.0, 0.0)),
    )
}

#[test]
fn public_segment_recomputes_other_parameter_after_endpoint_clamp() {
    // B 的 y>=1；到 x 轴的距离>=1，B起点与A中点恰好达到此下界。
    let (a, b) = segments();
    let pair = a.closest_points_to_segment(&b);
    assert_eq!(
        pair,
        (Point3::new(0.5, 0.0, 0.0), Point3::new(0.5, 1.0, 0.0))
    );
    assert_eq!(a.distance_to_segment(&b), 1.0);
}

#[test]
fn existing_distance_and_projection_preserve_analytic_endpoint_control() {
    let (a, b) = segments();
    assert_eq!(
        distance::segment_to_segment(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.5, 1.0, 0.0),
            XYZ::new(2.0, 2.0, 0.0)
        ),
        1.0
    );
    assert_eq!(
        projection::closest_points_segment_segment(&a, &b),
        (XYZ::new(0.5, 0.0, 0.0), XYZ::new(0.5, 1.0, 0.0))
    );
}

#[test]
fn public_f32_consumers_do_not_collapse_nonzero_millimetre_subsegments() {
    let scale = 1.0e-8;
    let a = Segment3::new(Point3::new(0.0, 0.0, 0.0), Point3::new(scale, 0.0, 0.0));
    let b = Segment3::new(
        Point3::new(scale * 0.5, scale, 0.0),
        Point3::new(scale * 2.0, scale * 2.0, 0.0),
    );
    let p = projection::closest_points_segment_segment(&a, &b);
    assert!((p.0.x - scale * 0.5).abs() <= scale * 1.0e-6);
    assert!((a.distance_to_segment(&b) - scale).abs() <= scale * 1.0e-6);
    let d = distance::segment_to_segment(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(scale, 0.0, 0.0),
        XYZ::new(scale * 0.5, scale, 0.0),
        XYZ::new(scale * 2.0, scale * 2.0, 0.0),
    );
    assert!((d - scale).abs() <= scale * 1.0e-6);
}
