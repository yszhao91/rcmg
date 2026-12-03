//! Fraction独立原件及中点/符号/反向范围；不以区间平均值作oracle。
use super::*;

#[test]
fn r7_edge7_exact_midpoint_rounds_to_even_in_both_stroke_directions() {
    // 原完整17V18E5F的edge7与X.y；Fraction算得t=16777243/33554432。
    let edge = [[-1., 0.5000005], [-0.99999976, -0.49999952]];
    let mut stroke = [[-1.5, -11. / 33554432.], [1.5, -11. / 33554432.]];
    for _ in 0..2 {
        assert_eq!(
            round_line_parameter_f32(edge, stroke, [0., 1.])
                .unwrap()
                .to_bits(),
            1056964622
        );
        stroke.reverse();
    }
    let LineIncidence::Point(hit) = certify_line_incidence_f32(edge, stroke).unwrap() else {
        panic!()
    };
    assert_ne!(
        (hit.parameters[0].lower() as f32).to_bits(),
        (hit.parameters[0].upper() as f32).to_bits()
    );
    let reversed = [edge[1], edge[0]];
    assert_eq!(
        round_line_parameter_f32(reversed, stroke, [1., 0.])
            .unwrap()
            .to_bits(),
        1056964622
    );
    // 原y的相邻f32落在真中点两侧；不能把小于显示精度的差误当相等。
    let y = stroke[0][1];
    for (offset, expected) in [(y.next_down(), 1056964622), (y.next_up(), 1056964621)] {
        assert_eq!(
            round_line_parameter_f32(edge, [[-1.5, offset], [1.5, offset]], [0., 1.])
                .unwrap()
                .to_bits(),
            expected
        );
    }
}

#[test]
fn native_rounding_keeps_original_96_fraction_references_for_both_adaptations() {
    for (row, line) in include_str!("../tests/reference.tsv").lines().enumerate() {
        let words = line.split('\t').collect::<alloc::vec::Vec<_>>();
        let f = |at: usize| f32::from_bits(u32::from_str_radix(words[at], 16).unwrap());
        let first = [[f(0), f(1)], [f(2), f(3)]];
        let second = [[f(4), f(5)], [f(6), f(7)]];
        for (at, (a, b)) in [(first, second), (second, first)].into_iter().enumerate() {
            assert_eq!(
                round_line_parameter_f32(a, b, [f(18), f(19)])
                    .unwrap()
                    .to_bits(),
                f(20 + at).to_bits(),
                "row {row}, curve {at}"
            );
        }
    }
}

#[test]
fn native_range_midpoints_underflow_signs_endpoints_and_invalid_inputs_are_explicit() {
    let first = [[0., 0.], [1., 0.]];
    let second = [[0.5, -1.], [0.5, 1.]];
    let tiny = f32::from_bits(1);
    for (range, bits) in [
        ([0., tiny], 0),
        ([tiny, tiny * 2.], 2),
        ([-tiny, 0.], 0x80000000),
        ([0., -tiny], 0x80000000),
        ([1., f32::from_bits(1_f32.to_bits() + 1)], 1_f32.to_bits()),
        (
            [
                f32::from_bits(1_f32.to_bits() + 1),
                f32::from_bits(1_f32.to_bits() + 2),
            ],
            1_f32.to_bits() + 2,
        ),
        ([2., -1.], 0.5_f32.to_bits()),
        ([-2., 1.], (-0.5_f32).to_bits()),
        ([-0., -0.], 0x80000000),
    ] {
        assert_eq!(
            round_line_parameter_f32(first, second, range)
                .unwrap()
                .to_bits(),
            bits
        );
    }
    for (point, range, expected) in [(0., [-0., 7.], -0_f32), (1., [3., -0.], -0_f32)] {
        let cross = [[point, -1.], [point, 1.]];
        assert_eq!(
            round_line_parameter_f32(first, cross, range)
                .unwrap()
                .to_bits(),
            expected.to_bits()
        );
    }
    assert_eq!(
        round_line_parameter_f32(first, second, [f32::NAN, 1.]),
        Err(LineIncidenceError::InvalidInput)
    );
    for other in [[[0., 1.], [1., 1.]], [[0., 0.], [2., 0.]]] {
        assert_eq!(
            round_line_parameter_f32(first, other, [0., 1.]),
            Err(LineIncidenceError::Uncertain)
        );
    }
    // 新合同：精确N==0是完整证书，宽范围的内部真零也规范为+0；不是猜区间中点。
    assert_eq!(
        round_line_parameter_f32(first, second, [-f32::MAX, f32::MAX])
            .unwrap()
            .to_bits(),
        0
    );
    // 真值为正/负MAX*minsubnormal，绝不为零；最窄f64参数包围已使native跨多个f32。
    for x in [tiny, -tiny] {
        assert_eq!(
            round_line_parameter_f32(
                [[-1., 0.], [1., 0.]],
                [[x, -1.], [x, 1.]],
                [-f32::MAX, f32::MAX],
            ),
            Err(LineIncidenceError::Uncertain)
        );
    }
}

#[test]
fn declared_constant_and_zero_ranges_do_not_bypass_line_eligibility() {
    let first = [[0., 0.], [1., 0.]];
    let second = [[0.5, -1.], [0.5, 1.]];
    for (range, bits) in [([7., 7.], 7_f32.to_bits()), ([-0., 0.], 0)] {
        assert_eq!(
            round_line_parameter_f32(first, second, range)
                .unwrap()
                .to_bits(),
            bits
        );
    }
    assert_eq!(
        round_line_parameter_f32(first, [[0., 1.], [1., 1.]], [7., 7.]),
        Err(LineIncidenceError::Uncertain),
        "常量range仍必须先具有唯一真交点"
    );
    assert_eq!(
        round_line_parameter_f32(first, [[0.5, 0.], [0.5, 0.]], [0., 1.]),
        Err(LineIncidenceError::InvalidInput)
    );
}
