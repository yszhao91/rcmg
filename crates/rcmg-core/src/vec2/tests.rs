use super::*;

#[test]
fn test_vec2_creation() {
    let v = Vec2::new(1.0, 2.0);
    assert_eq!(v.x(), 1.0);
    assert_eq!(v.y(), 2.0);
}

#[test]
fn test_vec2_constants() {
    assert_eq!(Vec2::<f32>::ZERO, Vec2::new(0.0, 0.0));
    assert_eq!(Vec2::<f32>::ONE, Vec2::new(1.0, 1.0));
    assert_eq!(Vec2::<f32>::X, Vec2::new(1.0, 0.0));
    assert_eq!(Vec2::<f32>::Y, Vec2::new(0.0, 1.0));
}

#[test]
fn test_vec2_addition() {
    let v1 = Vec2::new(1.0, 2.0);
    let v2 = Vec2::new(3.0, 4.0);
    let v3 = v1 + v2;
    assert_eq!(v3, Vec2::new(4.0, 6.0));
}

#[test]
fn test_vec2_subtraction() {
    let v1 = Vec2::new(3.0, 4.0);
    let v2 = Vec2::new(1.0, 2.0);
    let v3 = v1 - v2;
    assert_eq!(v3, Vec2::new(2.0, 2.0));
}

#[test]
fn test_vec2_scalar_multiplication() {
    let v1 = Vec2::new(1.0, 2.0);
    let v2 = v1 * 2.0;
    assert_eq!(v2, Vec2::new(2.0, 4.0));
}

#[test]
fn test_vec2_scalar_division() {
    let v1 = Vec2::new(2.0, 4.0);
    let v2 = v1 / 2.0;
    assert_eq!(v2, Vec2::new(1.0, 2.0));
}

#[test]
fn test_vec2_dot_product() {
    let v1 = Vec2::new(1.0, 0.0);
    let v2 = Vec2::new(0.0, 1.0);
    assert_eq!(v1.dot(v2), 0.0);

    let v3 = Vec2::new(1.0, 2.0);
    let v4 = Vec2::new(3.0, 4.0);
    assert_eq!(v3.dot(v4), 11.0);
}

#[test]
fn test_vec2_cross_product() {
    let v1 = Vec2::new(1.0, 0.0);
    let v2 = Vec2::new(0.0, 1.0);
    let cross = v1.cross(v2);
    assert_eq!(cross, 1.0);
}

#[test]
fn test_vec2_length() {
    let v = Vec2::new(3.0, 4.0);
    assert_eq!(v.length(), 5.0);
    assert_eq!(v.length_squared(), 25.0);
}

#[test]
fn test_vec2_normalize() {
    let v = Vec2::new(3.0, 4.0);
    let normalized = v.normalize();
    assert!((normalized.length() - 1.0).abs() < 1e-6);
    assert_eq!(normalized, Vec2::new(0.6, 0.8));
}

#[test]
fn test_vec2_negation() {
    let v = Vec2::new(1.0, -2.0);
    let neg_v = -v;
    assert_eq!(neg_v, Vec2::new(-1.0, 2.0));
}

#[test]
fn test_vec2_perp() {
    let v = Vec2::new(1.0, 0.0);
    let perp = v.perp();
    assert_eq!(perp, Vec2::new(0.0, 1.0));
}

#[test]
fn test_vec2_is_normalized() {
    let v1 = Vec2::new(1.0, 0.0);
    assert!(v1.is_normalized(1e-6));

    let v2 = Vec2::new(3.0, 4.0);
    assert!(!v2.is_normalized(1e-6));

    let v3 = v2.normalize();
    assert!(v3.is_normalized(1e-6));
}

#[test]
fn test_vec2_extend() {
    let v2 = Vec2::new(1.0, 2.0);
    let v3 = v2.extend(3.0);
    assert_eq!(v3.x(), 1.0);
    assert_eq!(v3.y(), 2.0);
    assert_eq!(v3.z(), 3.0);
}

// ========== 边界条件测试 ==========

#[test]
fn test_vec2_zero_vector() {
    let zero = Vec2::<f32>::ZERO;
    assert_eq!(zero.x(), 0.0);
    assert_eq!(zero.y(), 0.0);
    assert_eq!(zero.length(), 0.0);
}

#[test]
fn test_vec2_normalize_zero() {
    let zero = Vec2::<f32>::ZERO;
    let normalized = zero.normalize();
    assert!(normalized.x().is_nan() || normalized.x() == 0.0);
    assert!(normalized.y().is_nan() || normalized.y() == 0.0);
}

#[test]
fn test_vec2_very_small_vector() {
    let v = Vec2::<f32>::new(1e-20, 1e-20);
    let len = v.length();
    assert!(len.is_finite());
    assert!(len > 0.0);
}

#[test]
fn test_vec2_very_large_vector() {
    let v = Vec2::<f32>::new(1e10, 1e10);
    let len = v.length();
    assert!(len.is_finite());
    assert!(len > 0.0);
}

#[test]
fn test_vec2_orthogonal_dot_product() {
    let x = Vec2::<f32>::X;
    let y = Vec2::<f32>::Y;
    assert_eq!(x.dot(y), 0.0);
}

#[test]
fn test_vec2_scalar_multiply_zero() {
    let v = Vec2::<f32>::new(1.0, 2.0);
    let result = v * 0.0;
    assert_eq!(result, Vec2::ZERO);
}

#[test]
fn test_vec2_scalar_multiply_negative() {
    let v = Vec2::<f32>::new(1.0, 2.0);
    let result = v * -1.0;
    assert_eq!(result, Vec2::new(-1.0, -2.0));
}

#[test]
fn test_vec2_divide_by_one() {
    let v = Vec2::<f32>::new(3.0, 4.0);
    let result = v / 1.0;
    assert_eq!(result, v);
}

#[test]
fn test_vec2_add_zero() {
    let v = Vec2::<f32>::new(1.0, 2.0);
    let result = v + Vec2::ZERO;
    assert_eq!(result, v);
}

#[test]
fn test_vec2_subtract_self() {
    let v = Vec2::<f32>::new(1.0, 2.0);
    let result = v - v;
    assert_eq!(result, Vec2::ZERO);
}

#[test]
fn test_vec2_unit_vector_length() {
    let x = Vec2::<f32>::X;
    let y = Vec2::<f32>::Y;
    assert!((x.length() - 1.0).abs() < 1e-6);
    assert!((y.length() - 1.0).abs() < 1e-6);
}

#[test]
fn test_vec2_perp_orthogonal() {
    let v = Vec2::<f32>::new(3.0, 4.0);
    let p = v.perp();
    assert!((v.dot(p)).abs() < 1e-6);
}

#[test]
fn test_vec2_perp_length_preserved() {
    let v = Vec2::<f32>::new(3.0, 4.0);
    let p = v.perp();
    assert!((v.length() - p.length()).abs() < 1e-6);
}

#[test]
fn test_vec2_double_negation() {
    let v = Vec2::<f32>::new(1.0, 2.0);
    let result = -(-v);
    assert_eq!(result, v);
}

#[test]
fn test_vec2_parallel_cross_product() {
    let v = Vec2::<f32>::new(1.0, 2.0);
    let parallel = v * 2.0;
    assert_eq!(v.cross(parallel), 0.0);
}

#[test]
fn test_vec2_antiparallel_cross_product() {
    let v = Vec2::<f32>::new(1.0, 2.0);
    let antiparallel = v * -1.0;
    assert_eq!(v.cross(antiparallel), 0.0);
}
