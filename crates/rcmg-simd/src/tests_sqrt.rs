//! 平方根与倒数平方根的独立分类/解析值合同，同时覆盖原生与标量入口。

use crate::{F32x4, F64x2, scalar_math};

#[test]
fn scalar_sqrt_preserves_exact_positive_values_and_normal_extremes() {
    for (value, root) in [(1.0, 1.0), (4.0, 2.0), (16.0, 4.0), (64.0, 8.0)] {
        assert_eq!(scalar_math::sqrtf(value as f32), root as f32);
        assert_eq!(scalar_math::sqrt(value), root);
    }
    assert_eq!(
        scalar_math::sqrtf(f32::MIN_POSITIVE),
        f32::from_bits((127 - 63) << 23)
    );
    assert_eq!(
        scalar_math::sqrt(f64::MIN_POSITIVE),
        f64::from_bits((1023 - 511) << 52)
    );
}

#[test]
fn scalar_sqrt_preserves_signed_zero_and_ieee_special_values() {
    for zero in [0.0_f32, -0.0] {
        assert_eq!(scalar_math::sqrtf(zero).to_bits(), zero.to_bits());
    }
    for zero in [0.0_f64, -0.0] {
        assert_eq!(scalar_math::sqrt(zero).to_bits(), zero.to_bits());
    }
    assert_eq!(scalar_math::sqrtf(f32::INFINITY), f32::INFINITY);
    assert_eq!(scalar_math::sqrt(f64::INFINITY), f64::INFINITY);
    for value in [-1.0, f32::NEG_INFINITY, f32::NAN] {
        assert!(scalar_math::sqrtf(value).is_nan());
    }
    for value in [-1.0, f64::NEG_INFINITY, f64::NAN] {
        assert!(scalar_math::sqrt(value).is_nan());
    }
}

#[test]
fn vector_sqrt_preserves_zeros_and_exception_classification() {
    let result = F32x4::new(0.0, -0.0, 4.0, f32::INFINITY).sqrt().to_array();
    assert_eq!(result[0].to_bits(), 0.0_f32.to_bits());
    assert_eq!(result[1].to_bits(), (-0.0_f32).to_bits());
    assert_eq!(result[2], 2.0);
    assert_eq!(result[3], f32::INFINITY);
    let result = F32x4::new(-1.0, f32::NEG_INFINITY, f32::NAN, 16.0)
        .sqrt()
        .to_array();
    assert!(result[..3].iter().all(|value| value.is_nan()));
    assert_eq!(result[3], 4.0);
    let result = F64x2::new(0.0, -0.0).sqrt().to_array();
    assert_eq!(result[0].to_bits(), 0.0_f64.to_bits());
    assert_eq!(result[1].to_bits(), (-0.0_f64).to_bits());
    assert_eq!(
        F64x2::new(4.0, f64::INFINITY).sqrt().to_array(),
        [2.0, f64::INFINITY]
    );
    for value in [-1.0, f64::NEG_INFINITY, f64::NAN] {
        assert!(
            F64x2::splat(value)
                .sqrt()
                .to_array()
                .iter()
                .all(|v| v.is_nan())
        );
    }
}

#[test]
fn reciprocal_sqrt_keeps_native_approximation_contract() {
    // SSE 的原始 rsqrt 指令是近似值；不能借修复回退路径改变它或要求逐位精确。
    let result = F32x4::new(1.0, 4.0, 16.0, 64.0).rsqrt().to_array();
    for (actual, expected) in result.into_iter().zip([1.0, 0.5, 0.25, 0.125]) {
        assert!((actual - expected).abs() <= expected * 0.0005);
    }
    assert_eq!(F64x2::new(4.0, 16.0).rsqrt().to_array(), [0.5, 0.25]);
}

#[test]
fn reciprocal_sqrt_preserves_zero_infinity_and_invalid_classification() {
    let result = F32x4::new(0.0, -0.0, f32::INFINITY, -1.0)
        .rsqrt()
        .to_array();
    assert_eq!(result[0], f32::INFINITY);
    assert_eq!(result[1], f32::NEG_INFINITY);
    assert_eq!(result[2].to_bits(), 0.0_f32.to_bits());
    assert!(result[3].is_nan());
    assert!(
        F32x4::splat(f32::NAN)
            .rsqrt()
            .to_array()
            .iter()
            .all(|v| v.is_nan())
    );
    assert_eq!(
        F64x2::new(0.0, -0.0).rsqrt().to_array(),
        [f64::INFINITY, f64::NEG_INFINITY]
    );
    let result = F64x2::new(f64::INFINITY, -1.0).rsqrt().to_array();
    assert_eq!(result[0].to_bits(), 0.0_f64.to_bits());
    assert!(result[1].is_nan());
    assert!(
        F64x2::splat(f64::NAN)
            .rsqrt()
            .to_array()
            .iter()
            .all(|v| v.is_nan())
    );
}
