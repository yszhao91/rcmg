//! 公共证书比值比较合同；值来自line-cases.json的独立Fraction，不复制比值实现。
use crate::line_incidence::{exact_line_parameters_f32, round_line_parameter_f32};
use core::cmp::Ordering;

#[test]
fn different_determinants_same_exact_parameter_compare_equal() {
    let a = [[-1., 0.], [1., 0.]];
    let ab = exact_line_parameters_f32(a, [[0., -1.], [0., 1.]]).unwrap();
    let ac = exact_line_parameters_f32(a, [[-2., -2.], [2., 2.]]).unwrap();
    assert_eq!(ab[0].compare(&ac[0]), Ordering::Equal);
    assert_eq!(ab[0].compare_endpoint(false), Ordering::Greater);
    assert_eq!(ab[0].compare_endpoint(true), Ordering::Less);
}

#[test]
fn distinct_exact_parameters_equal_rn_still_compare_strictly() {
    let a = [[-1., 0.], [1., 0.]];
    let b = [[0., -1.], [0., 1.]];
    let c = [[2_f32.powi(-26), -1.], [2_f32.powi(-26), 1.]];
    assert_eq!(round_line_parameter_f32(a, b, [0., 1.]).unwrap(), 0.5);
    assert_eq!(round_line_parameter_f32(a, c, [0., 1.]).unwrap(), 0.5);
    let ab = exact_line_parameters_f32(a, b).unwrap();
    let ac = exact_line_parameters_f32(a, c).unwrap();
    assert_eq!(ab[0].compare(&ac[0]), Ordering::Less);
    assert_eq!(ac[0].compare(&ab[0]), Ordering::Greater);
}

#[test]
fn interior_round_zero_or_one_is_not_an_exact_endpoint() {
    let a = [[0., 0.], [1., 0.]];
    for (b, end, rounded, order) in [
        (
            [[0., -1.], [f32::from_bits(1), 1.]],
            false,
            0.,
            Ordering::Greater,
        ),
        (
            [[1., -1.], [1. - 2_f32.powi(-24), 1.]],
            true,
            1.,
            Ordering::Less,
        ),
    ] {
        assert_eq!(round_line_parameter_f32(a, b, [0., 1.]).unwrap(), rounded);
        let proof = exact_line_parameters_f32(a, b).unwrap();
        assert_eq!(proof[0].compare_endpoint(end), order);
    }
    for (b, end) in [
        ([[0., -1.], [0., 1.]], false),
        ([[1., -1.], [1., 1.]], true),
    ] {
        let proof = exact_line_parameters_f32(a, b).unwrap();
        assert_eq!(proof[0].compare_endpoint(end), Ordering::Equal);
    }
}
