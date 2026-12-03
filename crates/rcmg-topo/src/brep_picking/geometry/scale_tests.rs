//! dyadic解析三角见证；距离和参数由平面z=0手算，不以另一个相交算法作oracle。
use super::*;
#[test]
fn tiny_triangle_and_nonunit_direction_keep_original_ray_parameter() {
    for exponent in [-20, -14, 0, 20] {
        let side = 2_f32.powi(exponent);
        let triangle = [XYZ::ZERO, XYZ::new(side, 0., 0.), XYZ::new(0., side, 0.)];
        let origin = XYZ::new(side / 4., side / 4., 8.);
        let direction = XYZ::new(0., 0., -2.);
        let (parameter, point) = triangle_ray(triangle, origin, direction, 5.).unwrap();
        assert_eq!(parameter, 4.);
        assert_eq!(point, XYZ::new(side / 4., side / 4., 0.));
        assert!(triangle_ray(triangle, origin, direction, 3.).is_none());
    }
}
#[test]
fn shared_edge_is_closed_and_real_outside_behind_or_degenerate_stays_rejected() {
    let triangle = [XYZ::ZERO, XYZ::new(1., 0., 0.), XYZ::new(0., 1., 0.)];
    assert!(triangle_ray(triangle, XYZ::new(0.5, 0.5, 1.), XYZ::new(0., 0., -1.), 2.).is_some());
    assert!(
        triangle_ray(
            triangle,
            XYZ::new(0.75, 0.75, 1.),
            XYZ::new(0., 0., -1.),
            2.
        )
        .is_none()
    );
    assert!(triangle_ray(triangle, XYZ::new(0.25, 0.25, 1.), XYZ::new(0., 0., 1.), 2.).is_none());
    assert!(
        triangle_ray(
            [XYZ::ZERO; 3],
            XYZ::new(0., 0., 1.),
            XYZ::new(0., 0., -1.),
            2.
        )
        .is_none()
    );
}
