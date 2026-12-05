use super::*;

#[test]
fn test_f32_scalar() {
    assert_eq!(f32::ZERO, 0.0);
    assert_eq!(f32::ONE, 1.0);
    assert_eq!((-1.0f32).abs(), 1.0);
    assert_eq!(Scalar::min(1.0f32, 2.0), 1.0);
    assert_eq!(Scalar::max(1.0f32, 2.0), 2.0);
    assert_eq!(Scalar::clamp(5.0f32, 1.0, 3.0), 3.0);
}

#[test]
fn test_f32_float() {
    assert_eq!(4.0f32.sqrt(), 2.0);
    assert!((0.0f32.sin()).abs() < 1e-6);
    assert!((0.0f32.cos() - 1.0).abs() < 1e-6);
}

#[test]
fn test_i32_scalar() {
    assert_eq!(i32::ZERO, 0);
    assert_eq!(i32::ONE, 1);
    assert_eq!((-5i32).abs(), 5);
    assert_eq!(Scalar::min(1i32, 2), 1);
    assert_eq!(Scalar::max(1i32, 2), 2);
    assert_eq!(Scalar::clamp(5i32, 1, 3), 3);
}
