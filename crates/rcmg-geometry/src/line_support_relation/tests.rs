use super::*;
fn p(x: f32, y: f32, z: f32) -> XYZ<f32> {
    XYZ::new(x, y, z)
}
#[test]
fn exact_same_support_is_independent_of_axis_scale_and_direction() {
    let o = p(-1., 2., 4.);
    let d = p(2., -3., 0.5);
    let first = [o, o + d];
    let second = [o + d * 5., o - d * 2.];
    assert!(same_line_support_f32(first, second).unwrap());
    assert!(same_line_support_f32([first[1], first[0]], second).unwrap());
    for scale in [2f32.powi(-80), 1., 2f32.powi(80)] {
        assert!(
            same_line_support_f32(
                [p(0., 0., 0.), p(0., 0., scale)],
                [p(0., 0., -scale), p(0., 0., scale * 2.)]
            )
            .unwrap()
        );
    }
}
#[test]
fn genuine_tiny_bend_is_not_merged_by_world_tolerance() {
    let line = [p(0., 0., 0.), p(0., 0., 1.)];
    assert!(!same_line_support_f32(line, [p(0., 0., 1.), p(f32::from_bits(1), 0., 2.)]).unwrap());
    assert!(!same_line_support_f32(line, [p(1e-7, 0., 1.), p(1e-7, 0., 2.)]).unwrap());
    assert_eq!(
        same_line_support_f32(line, [p(0., 0., 0.); 2]),
        Err(LineSupportRelationError::DegenerateLine)
    );
    assert_eq!(
        same_line_support_f32(line, [p(f32::NAN, 0., 0.), p(0., 0., 1.)]),
        Err(LineSupportRelationError::NonFinite)
    );
}
