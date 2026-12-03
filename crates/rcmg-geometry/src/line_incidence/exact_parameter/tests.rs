use super::*;
use crate::line_incidence::round_line_parameter_f32;

#[test]
fn cached_unit_parameters_order_exactly_and_keep_true_endpoint_roles() {
    let line = [[0., 0.], [64., 0.]];
    let mut previous = None;
    for x in 0..=64 {
        let crossing = [[x as f32, -1.], [x as f32, 1.]];
        let [parameter, _] = exact_line_parameters_f32(line, crossing).unwrap();
        assert_eq!(
            parameter.compare_endpoint(false),
            if x == 0 {
                Ordering::Equal
            } else {
                Ordering::Greater
            }
        );
        assert_eq!(
            parameter.compare_endpoint(true),
            if x == 64 {
                Ordering::Equal
            } else {
                Ordering::Less
            }
        );
        if let Some(previous) = previous {
            assert_eq!(parameter.compare(&previous), Ordering::Greater);
        }
        let [reversed, _] = exact_line_parameters_f32([line[1], line[0]], crossing).unwrap();
        let mirrored = [[(64 - x) as f32, -1.], [(64 - x) as f32, 1.]];
        assert_eq!(
            reversed.compare(&exact_line_parameters_f32(line, mirrored).unwrap()[0]),
            Ordering::Equal
        );
        previous = Some(parameter);
    }
}

#[test]
fn different_exact_events_can_share_rn_but_must_not_compare_equal() {
    let line = [[0., 0.], [1., 0.]];
    let a = [[0.5, -1.], [0.5, 1.]];
    let b = [[0.5, -1.], [0.5_f32.next_up(), 1.]];
    assert_eq!(
        round_line_parameter_f32(line, a, [0., 1.])
            .unwrap()
            .to_bits(),
        0.5_f32.to_bits()
    );
    assert_eq!(
        round_line_parameter_f32(line, b, [0., 1.])
            .unwrap()
            .to_bits(),
        0.5_f32.to_bits()
    );
    let [a, _] = exact_line_parameters_f32(line, a).unwrap();
    let [b, _] = exact_line_parameters_f32(line, b).unwrap();
    assert_eq!(a.compare(&b), Ordering::Less);
    assert_eq!(b.compare(&a), Ordering::Greater);
}

#[test]
fn degree_four_comparison_keeps_extreme_and_subnormal_inputs_and_rejects_nonpoints() {
    let huge = f32::MAX;
    let tiny = f32::from_bits(1);
    let [large, _] =
        exact_line_parameters_f32([[-huge, 0.], [huge, 0.]], [[0., -huge], [0., huge]]).unwrap();
    let [small, _] =
        exact_line_parameters_f32([[0., 0.], [tiny, 0.]], [[0., -tiny], [tiny, tiny]]).unwrap();
    assert_eq!(large.compare(&small), Ordering::Equal);
    let line = [[0., 0.], [1., 0.]];
    for other in [
        line,
        [[2., 0.], [3., 0.]],
        [[0., 0.], [0., 0.]],
        [[f32::NAN, 0.], [0., 1.]],
    ] {
        assert!(exact_line_parameters_f32(line, other).is_err());
    }
}
