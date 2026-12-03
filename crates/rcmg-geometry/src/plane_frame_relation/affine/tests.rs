use super::*;
fn p(x: f32, y: f32, z: f32) -> XYZ<f32> {
    XYZ::new(x, y, z)
}
#[test]
fn exact_native_frame_point_keeps_offset_skew_and_exposes_rn_loss() {
    let frame = [p(131072., -65536., 32.), p(2., 0., 0.), p(1., 3., 0.)];
    assert_eq!(
        frame_point_matches_f32(frame, [1.5, 1.], p(131076., -65533., 32.)),
        Ok(true)
    );
    let frame = [p(1., 0., 0.), p(1., 0., 0.), p(0., 1., 0.)];
    let uv = [2.0f32.powi(-24), 0.];
    assert_eq!(frame_point_matches_f32(frame, uv, p(1., 0., 0.)), Ok(false));
    let bounds = frame_point_interval_f32(frame, uv).unwrap();
    let exact = 1. + 2.0f64.powi(-24);
    assert!(bounds[0].lower() <= exact && bounds[0].upper() >= exact);
}
#[test]
fn affine_support_uses_real_parameter_product_and_rejects_bad_frames() {
    let frame = [p(0., 0., 1.), p(1., 0., 0.), p(0., 1., 0.)];
    assert_eq!(
        affine_point_on_plane_support_f32(frame, p(0., 0., 0.), p(0., 0., 2.), 0.5),
        Ok(true)
    );
    // RN(3*RN(1/3))=1不是真实乘积等于1的证书。
    assert_eq!(
        affine_point_on_plane_support_f32(frame, p(0., 0., 0.), p(0., 0., 3.), 1. / 3.),
        Ok(false)
    );
    assert!(frame_point_interval_f32([p(0., 0., 0.); 3], [0., 0.]).is_err());
    assert!(frame_point_interval_f32(frame, [f32::NAN, 0.]).is_err());
}
