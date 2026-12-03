//! 受限域合同测试；越界 Err 与精确符号正确性分别检查。
#[path = "certified_predicate_range/golden.rs"]
mod golden;
use rcmg_geometry::{
    PredicateError, PredicateSign, incircle_sign, insphere_sign, orient2d_sign, orient3d_sign,
};

#[test]
fn normal_det_two_counterexample_is_explicitly_indeterminate() {
    let huge = f64::from_bits(0x7fe0_0000_0000_0000);
    let tiny = f64::from_bits(0x0010_0000_0000_0000);
    for (b, c) in [
        ([huge, 0.0], [0.0, tiny]),
        ([0.0, tiny], [huge, 0.0]),
        ([huge, 0.0], [0.0, f64::from_bits(1)]),
    ] {
        assert_eq!(
            orient2d_sign([0.0; 2], b, c),
            Err(PredicateError::UnsupportedDynamicRange)
        );
    }
}

#[test]
fn finite_f32_extreme_sign_combinations_do_not_degrade_to_error() {
    let magnitudes = [
        f32::from_bits(1),
        f32::from_bits(0x007f_ffff),
        f32::MIN_POSITIVE,
        f32::from_bits(0x3f80_0001),
        1.0,
        f32::MAX,
    ];
    for x in magnitudes {
        for y in magnitudes {
            for sx in [-1.0_f64, 1.0] {
                for sy in [-1.0_f64, 1.0] {
                    let result =
                        orient2d_sign([0.0; 2], [sx * x as f64, 0.0], [0.0, sy * y as f64])
                            .expect("有限f32二维方向必须在机器合同内");
                    assert_eq!(
                        result.sign,
                        if sx == sy {
                            PredicateSign::Positive
                        } else {
                            PredicateSign::Negative
                        }
                    );
                }
            }
        }
    }
    let high = f32::MAX as f64;
    let low = f32::from_bits(1) as f64;
    assert_eq!(
        orient2d_sign([high, low], [-high, low], [0.0, -low])
            .unwrap()
            .sign,
        PredicateSign::Positive
    );
}

#[test]
fn finite_f32_orientation3_extremes_remain_certified() {
    let high = f32::MAX as f64;
    let low = f32::from_bits(1) as f64;
    for sx in [-1.0_f64, 1.0] {
        for sy in [-1.0_f64, 1.0] {
            for sz in [-1.0_f64, 1.0] {
                let result = orient3d_sign(
                    [sx * high, 0.0, 0.0],
                    [0.0, sy * low, 0.0],
                    [0.0, 0.0, sz * low],
                    [0.0; 3],
                )
                .unwrap();
                assert_eq!(
                    result.sign,
                    if sx * sy * sz > 0.0 {
                        PredicateSign::Positive
                    } else {
                        PredicateSign::Negative
                    }
                );
            }
        }
    }
}

#[test]
fn degree_specific_bit_budget_has_explicit_boundary() {
    let accepted = f64::from_bits(((1023_u64 - 428) << 52) | 1); // 最低位2^-480。
    let rejected = f64::from_bits(((1023_u64 - 429) << 52) | 1); // 最低位2^-481。
    assert_eq!(
        orient2d_sign([0.0; 2], [1.0, 0.0], [0.0, accepted])
            .unwrap()
            .sign,
        PredicateSign::Positive
    );
    assert_eq!(
        orient2d_sign([0.0; 2], [1.0, 0.0], [0.0, rejected]),
        Err(PredicateError::UnsupportedDynamicRange)
    );
    let q = 2.0_f64.powi(-241);
    assert_eq!(
        orient2d_sign([0.0; 2], [1.0, 0.0], [0.0, q]).unwrap().sign,
        PredicateSign::Positive
    );
    assert_eq!(
        incircle_sign([1.0, 0.0], [0.0, q], [-1.0, 0.0], [0.0; 2]),
        Err(PredicateError::UnsupportedDynamicRange)
    );
}

#[test]
fn ordinary_lifted_predicates_keep_known_signs() {
    assert_eq!(
        incircle_sign([1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0; 2])
            .unwrap()
            .sign,
        PredicateSign::Positive
    );
    assert_eq!(
        insphere_sign(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0],
            [0.0; 3]
        )
        .unwrap()
        .sign,
        PredicateSign::Positive
    );
}

#[test]
fn zero_and_nonfinite_contracts_remain_explicit() {
    assert_eq!(
        orient2d_sign([-0.0; 2], [0.0; 2], [0.0; 2]).unwrap().sign,
        PredicateSign::Zero
    );
    assert_eq!(
        orient2d_sign([f64::NAN, 0.0], [1.0, 0.0], [0.0, 1.0]),
        Err(PredicateError::NonFiniteInput)
    );
}
