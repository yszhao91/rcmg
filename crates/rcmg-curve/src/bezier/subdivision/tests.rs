use super::*;
use crate::bezier::{CubicBezier, QuadraticBezier};
use rcmg_core::XYZ;

#[test]
fn structural_errors_leave_all_output_and_scratch_unchanged_before_arithmetic() {
    for fault in 0..4 {
        let points = [0, 1, 2];
        let mut left = [17; 3];
        let mut right = [23; 3];
        let mut scratch = [29; 4];
        let (p, l, r, s): (&[i32], &mut [i32], &mut [i32], &mut [i32]) = match fault {
            0 => (&[], &mut left, &mut right, &mut scratch),
            1 => (&points, &mut left[..2], &mut right, &mut scratch),
            2 => (&points, &mut left, &mut right[..2], &mut scratch),
            _ => (&points, &mut left, &mut right, &mut scratch[..2]),
        };
        assert!(split_control_polygon_into(p, l, r, s, |_, _| panic!("不应开始算术")).is_err());
        assert_eq!(left, [17; 3]);
        assert_eq!(right, [23; 3]);
        assert_eq!(scratch, [29; 4]);
    }
}

#[test]
fn original_quadratic_and_cubic_splits_keep_each_f32_operation_and_endpoint_bits() {
    let controls = [
        XYZ::new(-0.0, 0.125, -4.0),
        XYZ::new(16.0, -8.0, 2.0),
        XYZ::new(-32.0, 1.0, 7.0),
        XYZ::new(2.0, 4.0, -0.0),
    ];
    let bits = |p: XYZ<f32>| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    for t in [-1.0_f32, 0.0, 0.25, 0.5, 0.75, 1.0, 2.0] {
        let t = t.clamp(0.0, 1.0);
        // 原固定次数实现的独立兼容见证；不拿新版split再次生成expected。
        let q0 = controls[0] + (controls[1] - controls[0]) * t;
        let q1 = controls[1] + (controls[2] - controls[1]) * t;
        let q2 = controls[2] + (controls[3] - controls[2]) * t;
        let r0 = q0 + (q1 - q0) * t;
        let r1 = q1 + (q2 - q1) * t;
        let mid = r0 + (r1 - r0) * t;
        let (left, right) =
            CubicBezier::new(controls[0], controls[1], controls[2], controls[3]).split(t);
        assert_eq!(
            [left.p0, left.p1, left.p2, left.p3].map(bits),
            [controls[0], q0, r0, mid].map(bits)
        );
        assert_eq!(
            [right.p0, right.p1, right.p2, right.p3].map(bits),
            [mid, r1, q2, controls[3]].map(bits)
        );
        let (left, right) = QuadraticBezier::new(controls[0], controls[1], controls[2]).split(t);
        assert_eq!(
            [left.p0, left.p1, left.p2].map(bits),
            [controls[0], q0, r0].map(bits)
        );
        assert_eq!(
            [right.p0, right.p1, right.p2].map(bits),
            [r0, q1, controls[2]].map(bits)
        );
    }
}

#[test]
fn caller_arithmetic_strategy_and_scratch_tail_remain_the_only_policy() {
    let points = [0.0, 4.0, 0.0];
    let mut left = [0.0; 3];
    let mut right = [0.0; 3];
    let mut scratch = [41.0; 5];
    split_control_polygon_into(&points, &mut left, &mut right, &mut scratch, |a, b| {
        a * 0.5 + b * 0.5
    })
    .unwrap();
    assert_eq!(left, [0.0, 2.0, 2.0]);
    assert_eq!(right, [2.0, 2.0, 0.0]);
    assert_eq!(scratch[3..], [41.0; 2]);
}
