//! 原生常量和超越函数在统一Scalar入口保精度；不能先转f32再扩宽。
use rcmg_core::{FloatScalar, Scalar};

#[test]
fn native_f64_constants_are_not_widened_f32() {
    let value = 1.0 + f64::EPSILON;
    assert_eq!(<f64 as Scalar>::from_f64(value), value);
    assert_eq!(<f32 as Scalar>::from_f64(value), 1.0);
    assert_eq!(<f64 as FloatScalar>::MANTISSA_DIGITS, 53);
    assert_eq!(<f32 as FloatScalar>::MANTISSA_DIGITS, 24);
    assert_eq!(<f64 as FloatScalar>::EPSILON, f64::EPSILON);
    assert_eq!(<i32 as Scalar>::from_f64(-3.75), -3);
}

#[test]
fn hyperbolic_and_periodic_operations_keep_native_precision() {
    let value = 0.123456789012345_f64;
    assert!((<f64 as rcmg_traits::DifferentiableScalar>::sinh(value) - value.sinh()).abs() < 2e-17);
    assert!((<f64 as rcmg_traits::DifferentiableScalar>::cosh(value) - value.cosh()).abs() < 3e-16);
    assert_eq!(
        <f64 as rcmg_traits::DifferentiableScalar>::rem_euclid(-0.25, 1.0),
        0.75
    );
    assert_eq!(
        <f32 as rcmg_traits::DifferentiableScalar>::rem_euclid(-0.25, 1.0),
        0.75
    );
}
