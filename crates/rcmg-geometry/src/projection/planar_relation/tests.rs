//! 手算整数/二进制有理数的全区间oracle；不以被测核生成预期。
use super::*;
fn p(x: f32, y: f32, z: f32) -> XYZ<f32> {
    XYZ::new(x, y, z)
}
fn xy() -> [XYZ<f32>; 3] {
    [p(0., 0., 0.), p(1., 0., 0.), p(0., 1., 0.)]
}

#[test]
fn declared_native_rounding_has_a_bounded_relation_without_changing_strict_point_semantics() {
    let frame = [p(3., 5., 7.), p(1., 0., 0.5), p(0., 1., 0.25)];
    let uv = [0.3_f32, 0.7_f32];
    let point = frame[0] + frame[1] * uv[0] + frame[2] * uv[1];
    assert_eq!(
        crate::plane_frame_relation::point_on_plane_support_f32(frame, point),
        Ok(false)
    );
    assert_eq!(
        certify_planar_point_within_f32(frame, uv, point, 1e-5),
        Ok(true)
    );
    assert_eq!(
        certify_planar_point_within_f32(frame, uv, point, f32::from_bits(0x3380_0000)),
        Ok(false)
    );
}

#[test]
fn full_affine_interval_preserves_native_forward_and_reverse_trim_and_inclusive_budget() {
    let uv = [[0., 0.], [1., 0.]];
    let line = [p(0., 0., 0.), p(1., 0., 1.)];
    for range in [[1., 2.], [2., 1.], [-2., -1.], [-1., -2.]] {
        assert_eq!(
            certify_planar_line_within_f32(xy(), uv, line, range, 2.),
            Ok(true)
        );
        assert_eq!(
            certify_planar_line_within_f32(xy(), uv, line, range, 1.),
            Ok(false)
        );
    }
    let line = [p(0., 0., 0.25), p(1., 0., 0.25)];
    assert_eq!(
        certify_planar_line_within_f32(xy(), uv, line, [2., 4.], 0.25),
        Ok(true)
    );
    assert_eq!(
        certify_planar_line_within_f32(xy(), uv, line, [2., 4.], 0.125),
        Ok(false)
    );
}

#[test]
fn invalid_frame_and_nonfinite_or_degenerate_domain_never_produce_a_certificate() {
    let line = [p(0., 0., 0.), p(1., 0., 0.)];
    let uv = [[0., 0.], [1., 0.]];
    assert!(certify_planar_line_within_f32(xy(), uv, line, [0., 0.], 1e-5).is_err());
    for bad in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(certify_planar_line_within_f32(xy(), uv, line, [0., 1.], bad).is_err());
    }
    let mut frame = xy();
    frame[2] = frame[1];
    assert_eq!(
        certify_planar_line_within_f32(frame, uv, line, [0., 1.], 1e-5),
        Err(PlanarParameterRelationError::Frame(
            PlaneFrameRelationError::Degenerate
        ))
    );
}

#[test]
fn source_length_metric_preserves_non_unit_axes_and_extreme_f32_coefficients() {
    let frame = [p(0., 0., 0.), p(1024., 0., 0.), p(0., 1., 0.)];
    assert_eq!(
        certify_planar_parameters_within_f32(frame, [0., 0.], [1. / 1024., 0.], 1.),
        Ok(true)
    );
    assert_eq!(
        certify_planar_parameters_within_f32(frame, [0., 0.], [1. / 1024., 0.], 0.5),
        Ok(false)
    );
    let tiny = f32::from_bits(1);
    let frame = [p(0., 0., 0.), p(tiny, 0., 0.), p(0., tiny, 0.)];
    assert_eq!(
        certify_planar_point_within_f32(frame, [1., 0.], p(0., 0., 0.), tiny),
        Ok(true)
    );
    assert_eq!(
        certify_planar_point_within_f32(frame, [2., 0.], p(0., 0., 0.), tiny),
        Ok(false)
    );
    let frame = [p(0., 0., 0.), p(f32::MAX, 0., 0.), p(0., 1., 0.)];
    assert_eq!(
        certify_planar_point_within_f32(frame, [1., 0.], p(0., 0., 0.), f32::MAX),
        Ok(true)
    );
    assert_eq!(
        certify_planar_point_within_f32(frame, [2., 0.], p(0., 0., 0.), f32::MAX),
        Ok(false)
    );
}
