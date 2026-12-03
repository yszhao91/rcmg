//! 用独立整数/二进制幂代数判定全参数关系，不用被测展开式产生oracle。
use super::*;
fn p(x: f32, y: f32, z: f32) -> XYZ<f32> {
    XYZ::new(x, y, z)
}
fn xy() -> [XYZ<f32>; 3] {
    [p(0., 0., 0.), p(1., 0., 0.), p(0., 1., 0.)]
}
#[test]
fn exact_affine_certificate_survives_f32_reassociation_without_a_tolerance() {
    let frame = [p(0., 0., 0.), p(1., 1., 0.), p(-1., 1., 0.)];
    let line = [p(-1., -3., 0.), p(3., 1., 0.)];
    assert_eq!(
        planar_line_parameterization_matches_f32(frame, [[-2., -1.], [4., 0.]], line),
        Ok(true)
    );
    let t = 0.2_f32;
    let native = -1_f32 + 4_f32 * t;
    let mapped = (-2_f32 + 4_f32 * t) + 1_f32;
    assert_eq!(native.to_bits(), 3192704204);
    assert_eq!(mapped.to_bits(), 3192704208);
    assert_ne!(native, mapped, "同一精确参数关系不等于同一浮点求值顺序");
    assert_eq!(
        planar_line_parameterization_matches_f32(frame, [[2., -1.], [-4., 0.]], [line[1], line[0]]),
        Ok(true)
    );
    assert_eq!(
        planar_line_parameterization_matches_f32(frame, [[-2., -1.], [4., 0.]], [line[1], line[0]]),
        Ok(false),
        "相同几何线不等于同native参数方向"
    );
}
#[test]
fn near_mismatch_is_false_even_below_any_author_tolerance_or_rounded_f64_sum() {
    let line = [p(0., 0., 0.), p(1., 0., 0.)];
    assert_eq!(
        planar_line_parameterization_matches_f32(xy(), [[f32::from_bits(1), 0.], [1., 0.]], line),
        Ok(false)
    );
    let huge = 2_f32.powi(100);
    let frame = [p(huge, 0., 0.), p(1., 0., 0.), p(0., 1., 0.)];
    assert_eq!(
        planar_line_parameterization_matches_f32(
            frame,
            [[0., 0.], [1., 1.]],
            [p(huge, 0., 0.), p(huge, 1., 0.)]
        ),
        Ok(false),
        "不能先将原点加轴舍入后比较端点"
    );
}
#[test]
fn finite_extreme_original_f32_scales_keep_the_same_real_affine_map() {
    for scale in [
        f32::from_bits(1),
        2_f32.powi(-100),
        1.,
        2_f32.powi(100),
        f32::MAX,
    ] {
        let frame = [p(0., 0., 0.), p(scale, 0., 0.), p(0., scale, 0.)];
        assert_eq!(
            planar_line_parameterization_matches_f32(
                frame,
                [[0., 0.], [1., 0.]],
                [p(0., 0., 0.), p(scale, 0., 0.)]
            ),
            Ok(true),
            "{scale}"
        );
    }
}
#[test]
fn nonfinite_and_degenerate_inputs_are_not_mistaken_for_valid_nonmatching_curves() {
    let line = [p(0., 0., 0.), p(1., 0., 0.)];
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut frame = xy();
        frame[1].x = bad;
        assert_eq!(
            planar_line_parameterization_matches_f32(frame, [[0., 0.], [1., 0.]], line),
            Err(PlanarLineRelationError::NonFinite)
        );
        assert_eq!(
            planar_line_parameterization_matches_f32(xy(), [[0., bad], [1., 0.]], line),
            Err(PlanarLineRelationError::NonFinite)
        );
        assert_eq!(
            planar_line_parameterization_matches_f32(
                xy(),
                [[0., 0.], [1., 0.]],
                [p(bad, 0., 0.), line[1]]
            ),
            Err(PlanarLineRelationError::NonFinite)
        );
    }
    let mut frame = xy();
    frame[2] = frame[1];
    assert_eq!(
        planar_line_parameterization_matches_f32(frame, [[0., 0.], [1., 0.]], line),
        Err(PlanarLineRelationError::DegenerateFrame)
    );
    assert_eq!(
        planar_line_parameterization_matches_f32(xy(), [[0., 0.], [0., 0.]], line),
        Err(PlanarLineRelationError::DegenerateLine)
    );
    assert_eq!(
        planar_line_parameterization_matches_f32(xy(), [[0., 0.], [1., 0.]], [line[0], line[0]]),
        Err(PlanarLineRelationError::DegenerateLine)
    );
}
