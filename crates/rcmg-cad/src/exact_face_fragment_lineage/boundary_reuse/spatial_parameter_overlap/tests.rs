use super::*;

fn arc(normal: XYZ<f32>, reference_direction: XYZ<f32>, radius: f32) -> CurveGeometry {
    CurveGeometry::CircularArc {
        center: XYZ::ZERO,
        normal,
        reference_direction,
        radius,
        start_angle: -core::f32::consts::TAU,
        end_angle: core::f32::consts::TAU,
    }
}

#[test]
fn rotated_reference_frames_recover_partial_overlap() {
    let first = arc(XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0), 2.0);
    let second = arc(XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 1.0, 0.0), 2.0);
    let overlap = recover_containment_overlap(
        &first,
        (0.2, 1.2),
        &second,
        (-core::f32::consts::FRAC_PI_2 + 0.6, -core::f32::consts::FRAC_PI_2 + 1.6),
        1.0e-5,
    )
    .expect("旋转参考轴的同圆圆弧应恢复公共区间");
    assert!((overlap.first.0 - 0.6).abs() <= 2.0e-5);
    assert!((overlap.first.1 - 1.2).abs() <= 2.0e-5);
    for (first_parameter, second_parameter) in [
        (overlap.first.0, overlap.second.0),
        (overlap.first.1, overlap.second.1),
    ] {
        assert!(
            (evaluate_curve(&first, first_parameter) - evaluate_curve(&second, second_parameter))
                .length()
                <= 2.0e-5
        );
    }
}

#[test]
fn opposite_normals_recover_reversed_parameter_direction() {
    let first = arc(XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0), 3.0);
    let second = arc(XYZ::new(0.0, 0.0, -1.0), XYZ::new(1.0, 0.0, 0.0), 3.0);
    let overlap = recover_containment_overlap(&first, (0.2, 1.2), &second, (-1.2, -0.2), 1.0e-5)
        .expect("反向法向的同圆圆弧应恢复反向参数映射");
    assert!(overlap.reversed);
    assert!(overlap.second.1 < overlap.second.0);
}

#[test]
fn different_radius_is_rejected() {
    let first = arc(XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0), 2.0);
    let second = arc(XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0), 2.1);
    assert!(
        recover_containment_overlap(&first, (0.2, 1.2), &second, (0.2, 1.2), 1.0e-5)
            .is_none()
    );
}

#[test]
fn post_certificate_requires_the_complete_recovered_ranges() {
    let first = arc(XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 0.0), 2.0);
    let second = arc(XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 1.0, 0.0), 2.0);
    let second_range = (
        -core::f32::consts::FRAC_PI_2 + 0.2,
        -core::f32::consts::FRAC_PI_2 + 1.2,
    );
    assert!(containment_overlap_certified(
        &first,
        (0.2, 1.2),
        &second,
        second_range,
        false,
        1.0e-5,
    ));
    assert!(!containment_overlap_certified(
        &first,
        (0.2, 1.3),
        &second,
        second_range,
        false,
        1.0e-5,
    ));
}
