//! 独立简单有理值/原端点作为oracle，不以待测参数重建重叠区间。
use super::*;
use crate::line_incidence::{
    LineIncidence, LineIncidenceExact, certify_line_incidence_exact_f32,
    certify_line_incidence_f32, exact_line_parameters_f32, round_line_parameter_f32,
};
use core::cmp::Ordering;

fn overlap(a: [[f32; 2]; 2], b: [[f32; 2]; 2]) -> CertifiedLineOverlap {
    let LineIncidenceExact::Overlap(value) = certify_line_incidence_exact_f32(a, b).unwrap() else {
        panic!("应为正长度共线重叠")
    };
    value
}

#[test]
fn partial_overlap_retains_both_events_and_each_direction_native_parameters() {
    // [0,2]与[1,3]共同域[1,2]；两侧参数分别[1/2,1]和[0,1/2]。
    for (reverse_a, reverse_b, points, parameters) in [
        (false, false, [1., 2.], [[0.5, 0.], [1., 0.5]]),
        (false, true, [1., 2.], [[0.5, 1.], [1., 0.5]]),
        (true, false, [2., 1.], [[0., 0.5], [0.5, 0.]]),
        (true, true, [2., 1.], [[0., 0.5], [0.5, 1.]]),
    ] {
        let mut a = [[0., 0.], [2., 0.]];
        let mut b = [[1., 0.], [3., 0.]];
        if reverse_a {
            a.reverse();
        }
        if reverse_b {
            b.reverse();
        }
        let value = overlap(a, b);
        for (at, end) in value.ends().unwrap().iter().enumerate() {
            assert_eq!(end.round_point().unwrap(), [points[at], 0.]);
            for (side, &parameter) in parameters[at].iter().enumerate() {
                assert_eq!(end.round_parameter(side, [0., 1.]).unwrap(), parameter);
                assert_eq!(
                    end.round_parameter(side, [2., 4.]).unwrap(),
                    2. + 2. * parameter
                );
                assert_eq!(
                    end.round_parameter(side, [7., 3.]).unwrap(),
                    7. - 4. * parameter
                );
            }
            // Getter应逐值保留原端点hit缓存；原外包除法即便真t=1/2也不承诺零宽。
            let raw = crate::line_incidence::endpoint_hit(a, b, [points[at], 0.]).unwrap();
            assert_eq!(end.parameter_bounds(), raw.parameters);
            for (side, bound) in end.parameter_bounds().into_iter().enumerate() {
                let exact = f64::from(parameters[at][side]);
                assert!(bound.lower() <= exact && exact <= bound.upper());
                if matches!(parameters[at][side], 0. | 1.) {
                    assert_eq!([bound.lower(), bound.upper()], [exact; 2]);
                }
            }
            let bounds = end.point_bounds();
            assert_eq!(
                [bounds[0].lower(), bounds[0].upper()],
                [f64::from(points[at]); 2]
            );
            assert_eq!([bounds[1].lower(), bounds[1].upper()], [0.; 2]);
        }
        let [first, last] = value.into_ends().unwrap().map(|end| end.into_parameters());
        assert_eq!(first[0].compare(&last[0]), Ordering::Less);
        assert_eq!(
            first[1].compare(&last[1]),
            if reverse_a == reverse_b {
                Ordering::Less
            } else {
                Ordering::Greater
            }
        );
    }
}

#[test]
fn containment_uses_original_endpoints_and_reuses_exact_nondyadic_comparison() {
    let a = [[0., 0.], [3., 0.]];
    let value = overlap(a, [[2., 0.], [1., 0.]]);
    for (at, (coordinate, local_bits, native)) in [(1., 1051372203, 3.), (2., 1059760811, 4.)]
        .into_iter()
        .enumerate()
    {
        let end = &value.ends().unwrap()[at];
        assert_eq!(end.round_point().unwrap(), [coordinate, 0.]);
        assert_eq!(
            end.round_parameter(0, [0., 1.]).unwrap().to_bits(),
            local_bits
        );
        assert_eq!(end.round_parameter(0, [2., 5.]).unwrap(), native);
        assert_eq!(
            end.round_parameter(1, [7., 4.]).unwrap(),
            if at == 0 { 4. } else { 7. }
        );
    }
    // 原唯一交点x=1的同一源参数应与Overlap第一端精确相等；不比较RN值猜身份。
    let LineIncidenceExact::Point(point) =
        certify_line_incidence_exact_f32(a, [[1., -1.], [1., 1.]]).unwrap()
    else {
        panic!()
    };
    let [first, last] = value.into_ends().unwrap().map(|end| end.into_parameters());
    assert_eq!(
        first[0].compare(&point.into_parameters()[0]),
        Ordering::Equal
    );
    assert_eq!(first[0].compare(&last[0]), Ordering::Less);
    assert_eq!(first[1].compare_endpoint(true), Ordering::Equal);
    assert_eq!(last[1].compare_endpoint(false), Ordering::Equal);
}

#[test]
fn identical_and_vertical_negative_axis_are_ordered_by_first_local_domain() {
    let a = [[-3., 2.], [5., 2.]];
    for b in [a, [a[1], a[0]]] {
        let value = overlap(a, b);
        assert_eq!(value.ends().unwrap()[0].round_point().unwrap(), a[0]);
        assert_eq!(value.ends().unwrap()[1].round_point().unwrap(), a[1]);
        assert_eq!(
            value.ends().unwrap()[0]
                .round_parameter(0, [-0., 7.])
                .unwrap()
                .to_bits(),
            (-0_f32).to_bits()
        );
        assert_eq!(
            value.ends().unwrap()[1]
                .round_parameter(0, [7., -0.])
                .unwrap()
                .to_bits(),
            (-0_f32).to_bits()
        );
    }
    let value = overlap([[2., 4.], [2., -4.]], [[2., -2.], [2., 2.]]);
    for (at, (y, first, second)) in [(2., 0.25, 1.), (-2., 0.75, 0.)].into_iter().enumerate() {
        assert_eq!(value.ends().unwrap()[at].round_point().unwrap(), [2., y]);
        assert_eq!(
            value.ends().unwrap()[at]
                .round_parameter(0, [0., 1.])
                .unwrap(),
            first
        );
        assert_eq!(
            value.ends().unwrap()[at]
                .round_parameter(1, [0., 1.])
                .unwrap(),
            second
        );
    }
}

#[test]
fn subnormal_points_and_midpoint_rounds_keep_existing_scalar_contracts() {
    let tiny = f32::from_bits(1);
    let value = overlap([[0., 0.], [tiny * 4., 0.]], [[tiny, 0.], [tiny * 2., 0.]]);
    assert_eq!(
        value.ends().unwrap()[0].round_point().unwrap()[0].to_bits(),
        1
    );
    assert_eq!(
        value.ends().unwrap()[1].round_point().unwrap()[0].to_bits(),
        2
    );
    let end = &value.ends().unwrap()[1]; // 第一侧alpha=1/2，不是整线唯一交点。
    for (range, bits) in [
        ([0., tiny], 0),
        ([-tiny, 0.], 0x80000000),
        ([-0., -0.], 0x80000000),
        ([-f32::MAX, f32::MAX], 0),
        ([1., f32::from_bits(1065353217)], 1065353216),
        (
            [f32::from_bits(1065353217), f32::from_bits(1065353218)],
            1065353218,
        ),
    ] {
        assert_eq!(end.round_parameter(0, range).unwrap().to_bits(), bits);
    }
    assert_eq!(
        end.round_parameter(2, [0., 1.]),
        Err(LineIncidenceError::InvalidInput)
    );
    assert_eq!(
        end.round_parameter(0, [f32::NAN, 1.]),
        Err(LineIncidenceError::InvalidInput)
    );
    // 真值MAX*2^-149非零；原非相邻宽区间仍拒绝，不因Overlap放松资格。
    let broad = overlap([[-1., 0.], [1., 0.]], [[tiny, 0.], [2., 0.]]);
    assert_eq!(
        broad.ends().unwrap()[0].round_parameter(0, [-f32::MAX, f32::MAX]),
        Err(LineIncidenceError::Uncertain)
    );
}

#[test]
fn near_parallel_touch_and_invalid_inputs_do_not_become_positive_overlap() {
    let a = [[0., 0.], [2., 0.]];
    let off = f32::from_bits(1);
    assert!(matches!(
        certify_line_incidence_exact_f32(a, [[1., off], [3., off]]),
        Ok(LineIncidenceExact::Disjoint)
    ));
    assert!(matches!(
        certify_line_incidence_exact_f32(a, [[2., 0.], [3., 0.]]),
        Ok(LineIncidenceExact::Point(_))
    ));
    for b in [
        [[1., 0.]; 2],
        [[f32::NAN, 0.], [3., 0.]],
        [[1., 0.], [f32::INFINITY, 0.]],
    ] {
        assert!(matches!(
            certify_line_incidence_exact_f32(a, b),
            Err(LineIncidenceError::InvalidInput)
        ));
    }
    // 原unit API与“只接唯一Point”的旧参数入口保持原合同。
    let b = [[1., 0.], [3., 0.]];
    assert_eq!(certify_line_incidence_f32(a, b), Ok(LineIncidence::Overlap));
    assert_eq!(
        round_line_parameter_f32(a, b, [0., 1.]),
        Err(LineIncidenceError::Uncertain)
    );
    assert!(matches!(
        exact_line_parameters_f32(a, b),
        Err(LineIncidenceError::Uncertain)
    ));
}
