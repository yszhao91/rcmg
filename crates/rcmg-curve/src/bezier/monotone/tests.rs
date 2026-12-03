//! 导数Bernstein正基的独立控制序列条件；不调用自交算法构造预期。
use super::*;
fn p(x: f32, y: f32, z: f32) -> XYZ<f32> {
    XYZ::new(x, y, z)
}
#[test]
fn weak_control_monotonicity_certifies_repeated_endpoint_controls_and_reverse() {
    let controls = [p(0., 0., 0.), p(0., 2., 0.), p(1., -2., 0.), p(3., 0., 0.)];
    assert_eq!(monotone_coordinate(&controls), Some(0));
    let mut reversed = controls;
    reversed.reverse();
    assert_eq!(monotone_coordinate(&reversed), Some(0));
    let shifted = controls.map(|v| p(1024. - v.x * 2., -256. + v.y * 4., v.z));
    assert_eq!(monotone_coordinate(&shifted), Some(0));
    // 末端导数为零也不妨碍开区间严格单调。
    assert_eq!(
        monotone_coordinate(&[p(0., 0., 0.), p(1., 0., 0.), p(3., 0., 0.), p(3., 0., 0.)]),
        Some(0)
    );
}
#[test]
fn coordinate_choice_and_subnormal_order_do_not_require_nonzero_computed_derivative() {
    let s = f32::from_bits(1);
    assert_eq!(
        monotone_coordinate(&[p(0., 0., 0.), p(s, 0., 0.), p(s, 0., 0.), p(2. * s, 0., 0.)]),
        Some(0)
    );
    assert_eq!(
        monotone_coordinate(&[p(0., 0., 1.), p(0., 0., 2.)]),
        Some(2)
    );
    assert_eq!(
        monotone_coordinate(&[p(0., 0., 0.), p(1., 1., 0.), p(0., 2., 0.)]),
        Some(1)
    );
}
#[test]
fn constant_invalid_closed_and_backtracking_nets_remain_uncertified() {
    assert_eq!(monotone_coordinate(&[]), None);
    assert_eq!(monotone_coordinate(&[p(0., 0., 0.)]), None);
    assert_eq!(monotone_coordinate(&[p(0., 0., 0.); 4]), None);
    assert_eq!(monotone_coordinate(&[p(-0., 0., 0.), p(0., -0., 0.)]), None);
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(monotone_coordinate(&[p(0., 0., 0.), p(1., bad, 0.)]), None);
    }
    assert_eq!(
        monotone_coordinate(&[p(0., 0., 0.), p(2., 0., 0.), p(-1., 0., 0.), p(1., 0., 0.)]),
        None
    );
    assert_eq!(
        monotone_coordinate(&[p(0., 0., 0.), p(1., 1., 0.), p(-1., 1., 0.), p(0., 0., 0.)]),
        None
    );
}
#[test]
fn original_subdivision_owner_exposes_monotone_subdomain_without_certifying_whole_fold() {
    let controls = [p(0., 0., 0.), p(2., 0., 0.), p(-1., 0., 0.), p(1., 0., 0.)];
    assert_eq!(monotone_coordinate(&controls), None);
    let mut left = controls;
    let mut right = controls;
    let mut scratch = controls;
    crate::bezier::split_control_polygon_into(
        &controls,
        &mut left,
        &mut right,
        &mut scratch,
        |a, b| a * 0.75 + b * 0.25,
    )
    .unwrap();
    // 独立有理子域[0,1/4]的x控制值是[0,1/2,11/16,23/32]。
    assert_eq!(left.map(|v| v.x), [0., 0.5, 11. / 16., 23. / 32.]);
    assert_eq!(monotone_coordinate(&left), Some(0));
    let mut reversed = left;
    reversed.reverse();
    assert_eq!(monotone_coordinate(&reversed), Some(0));
    assert_eq!(monotone_coordinate(&right), None);
}
