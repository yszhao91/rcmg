//! 用整系数/二进制幂手算支撑，不借被测行列式产生预期。
use super::*;
fn xyz(a: [f32; 3]) -> XYZ<f32> {
    XYZ::new(a[0], a[1], a[2])
}
fn frame(o: [f32; 3], u: [f32; 3], v: [f32; 3]) -> [XYZ<f32>; 3] {
    [xyz(o), xyz(u), xyz(v)]
}

#[test]
fn plane_frame_support_keeps_translation_oblique_native_axes_and_orientation_exact() {
    // x-y=0；两组U/V同向但非单位/非正交，原点沿同面平移。
    let a = frame([0.; 3], [1., 1., 0.], [0., 0., 2.]);
    let b = frame([3., 3., 5.], [2., 2., 2.], [1., 1., 4.]);
    assert_eq!(same_oriented_plane_support_f32(a, b), Ok(true));
    assert_eq!(same_oriented_plane_support_f32(b, a), Ok(true));
    let mut reverse = b;
    reverse.swap(1, 2);
    assert_eq!(same_oriented_plane_support_f32(a, reverse), Ok(false));
    let a = frame([-2., 1., 0.], [0., -1., 0.], [0., 0., 1.]);
    let b = frame([-2., 1., 1.], [0., 0., 1.], [0., 1., 0.]);
    assert_eq!(same_oriented_plane_support_f32(a, b), Ok(true));
}

#[test]
fn plane_frame_support_rejects_near_parallel_near_coplanar_and_invalid_inputs_without_epsilon() {
    let a = frame([0.; 3], [1., 0., 0.], [0., 1., 0.]);
    let parallel = frame([0., 0., 2_f32.powi(-100)], [1., 0., 0.], [0., 1., 0.]);
    assert_eq!(same_oriented_plane_support_f32(a, parallel), Ok(false));
    let tilted = frame([0.; 3], [1., 0., 2_f32.powi(-100)], [0., 1., 0.]);
    assert_eq!(same_oriented_plane_support_f32(a, tilted), Ok(false));
    let degenerate = frame([0.; 3], [1., 2., 3.], [2., 4., 6.]);
    assert_eq!(
        same_oriented_plane_support_f32(a, degenerate),
        Err(PlaneFrameRelationError::Degenerate)
    );
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut invalid = a;
        invalid[0].x = value;
        assert_eq!(
            same_oriented_plane_support_f32(invalid, a),
            Err(PlaneFrameRelationError::NonFinite)
        );
    }
}

#[test]
fn plane_frame_support_uses_original_f32_coefficients_across_extreme_exponents() {
    for scale in [
        f32::from_bits(1),
        2_f32.powi(-100),
        1.,
        2_f32.powi(100),
        f32::MAX,
    ] {
        let a = frame([0.; 3], [scale, 0., 0.], [0., scale, 0.]);
        let b = frame([scale, scale, 0.], [0., scale, 0.], [-scale, 0., 0.]);
        assert_eq!(
            same_oriented_plane_support_f32(a, b),
            Ok(true),
            "scale={scale}"
        );
    }
    // f64直接加原点与轴会把1丢在2^100上；输入轴不能先造舍入后的三个平面点。
    let huge = 2_f32.powi(100);
    let a = frame([huge, 0., 0.], [1., 0., 0.], [0., 1., 0.]);
    let b = frame([0.; 3], [1., 0., 0.], [0., 1., 0.]);
    assert_eq!(same_oriented_plane_support_f32(a, b), Ok(true));
}

#[test]
fn point_plane_support_preserves_exact_oblique_membership_and_rejects_nearby_layers() {
    let f = frame([3., 3., 5.], [2., 2., 2.], [1., 1., 4.]);
    assert_eq!(point_on_plane_support_f32(f, xyz([7., 7., 11.])), Ok(true));
    assert_eq!(
        point_on_plane_support_f32(f, xyz([7., f32::from_bits(7f32.to_bits() + 1), 11.])),
        Ok(false)
    );
    let huge = 2f32.powi(100);
    let f = frame([huge, huge, 0.], [1., 0., 0.], [0., 1., 0.]);
    assert_eq!(
        point_on_plane_support_f32(f, xyz([huge, huge, 0.])),
        Ok(true)
    );
    assert_eq!(
        point_on_plane_support_f32(f, xyz([huge, huge, f32::from_bits(1)])),
        Ok(false)
    );
    assert_eq!(
        point_on_plane_support_f32(f, xyz([f32::NAN, 0., 0.])),
        Err(PlaneFrameRelationError::NonFinite)
    );
}
