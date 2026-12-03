//! 圆弧数学区间合同；不把libm输出当认证的真值oracle。
use rcmg_core::XYZ;
use rcmg_curve::arc::frame_interval_bounds;

#[test]
fn nonfinite_angles_or_frame_never_turn_into_a_finite_interval() {
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for angles in [(invalid, 0.), (0., invalid)] {
            assert!(frame_interval_bounds(XYZ::ZERO, [XYZ::X, XYZ::Y], [1.; 2], angles).is_none());
        }
        assert!(
            frame_interval_bounds(
                XYZ::new(invalid, 0., 0.),
                [XYZ::X, XYZ::Y],
                [1.; 2],
                (0., 1.)
            )
            .is_none()
        );
        assert!(
            frame_interval_bounds(
                XYZ::ZERO,
                [XYZ::new(1., invalid, 0.), XYZ::Y],
                [1.; 2],
                (0., 1.)
            )
            .is_none()
        );
        assert!(
            frame_interval_bounds(XYZ::ZERO, [XYZ::X, XYZ::Y], [invalid, 1.], (0., 1.)).is_none()
        );
    }
}

#[test]
fn shrinking_angle_interval_preserves_exact_zero_angle_point() {
    let center = XYZ::new(3., -2., 7.);
    let wide = frame_interval_bounds(center, [XYZ::X, XYZ::Y], [2., 4.], (-1., 1.)).unwrap();
    let tight = frame_interval_bounds(center, [XYZ::X, XYZ::Y], [2., 4.], (-1e-6, 1e-6)).unwrap();
    let exact = XYZ::new(5., -2., 7.);
    assert!(tight.0.x <= exact.x && exact.x <= tight.1.x);
    assert!(tight.0.y <= exact.y && exact.y <= tight.1.y);
    assert!(tight.0.z <= exact.z && exact.z <= tight.1.z);
    assert!(tight.1.y - tight.0.y < (wide.1.y - wide.0.y) * 1e-3);
    assert_eq!(
        tight,
        frame_interval_bounds(center, [XYZ::X, XYZ::Y], [2., 4.], (1e-6, -1e-6)).unwrap()
    );
}
