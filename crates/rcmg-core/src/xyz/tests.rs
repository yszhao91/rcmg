//! 原坐标运算回归；正文从原文件迁入。
use super::*;
// 原内嵌测试通过父模块取得此trait；拆分后显式保留相同方法解析上下文。
use crate::Scalar;

#[test]
fn test_new() {
    let xyz = XYZ::new(1.0, 2.0, 3.0);
    assert_eq!(xyz.x, 1.0);
    assert_eq!(xyz.y, 2.0);
    assert_eq!(xyz.z, 3.0);
}

#[test]
fn test_add() {
    let a = XYZ::new(1.0, 2.0, 3.0);
    let b = XYZ::new(4.0, 5.0, 6.0);
    assert_eq!(a + b, XYZ::new(5.0, 7.0, 9.0));
}

#[test]
fn test_dot() {
    let a = XYZ::new(1.0, 0.0, 0.0);
    let b = XYZ::new(0.0, 1.0, 0.0);
    assert_eq!(a.dot(b), 0.0);

    let c = XYZ::new(1.0, 2.0, 3.0);
    let d = XYZ::new(4.0, 5.0, 6.0);
    assert_eq!(c.dot(d), 32.0);
}

#[test]
fn test_cross() {
    let a = XYZ::new(1.0, 0.0, 0.0);
    let b = XYZ::new(0.0, 1.0, 0.0);
    assert_eq!(a.cross(b), XYZ::new(0.0, 0.0, 1.0));
}

#[test]
fn test_length() {
    let xyz = XYZ::new(3.0, 4.0, 0.0);
    assert_eq!(xyz.length(), 5.0);
}

#[test]
fn test_normalize() {
    let xyz = XYZ::new(3.0, 4.0, 0.0);
    let n = xyz.normalize();
    assert!((n.length() - 1.0).abs() < 1e-6);
}

#[test]
fn test_reflect() {
    let v = XYZ::new(1.0, -1.0, 0.0).normalize();
    let n = XYZ::new(0.0, 1.0, 0.0);
    let r = v.reflect(n);
    assert!((r.x - 1.0 / 2.0_f32.sqrt()).abs() < 1e-6);
    assert!((r.y - 1.0 / 2.0_f32.sqrt()).abs() < 1e-6);
}

#[test]
fn test_f64() {
    let a = XYZ::<f64>::new(1.0, 2.0, 3.0);
    let b = XYZ::<f64>::new(4.0, 5.0, 6.0);
    assert_eq!(a.dot(b), 32.0);
}

#[test]
fn test_i32() {
    let a = XYZ::<i32>::new(1, 2, 3);
    let b = XYZ::<i32>::new(4, 5, 6);
    assert_eq!(a + b, XYZ::new(5, 7, 9));
    assert_eq!(a.dot(b), 32);
}

// ========== 边界条件测试 ==========

#[test]
fn test_zero_xyz() {
    let zero = XYZ::<f32>::ZERO;
    assert_eq!(zero.x, 0.0);
    assert_eq!(zero.y, 0.0);
    assert_eq!(zero.z, 0.0);
    assert_eq!(zero.length(), 0.0);
}

#[test]
fn test_normalize_zero() {
    let zero = XYZ::<f32>::ZERO;
    let normalized = zero.normalize();
    assert!(normalized.x.is_nan() || normalized.x == 0.0);
    assert!(normalized.y.is_nan() || normalized.y == 0.0);
    assert!(normalized.z.is_nan() || normalized.z == 0.0);
}

#[test]
fn test_very_small_xyz() {
    let v = XYZ::<f32>::new(1e-20, 1e-20, 1e-20);
    let len = v.length();
    assert!(len.is_finite());
    assert!(len > 0.0);
}

#[test]
fn test_very_large_xyz() {
    let v = XYZ::<f32>::new(1e10, 1e10, 1e10);
    let len = v.length();
    assert!(len.is_finite());
    assert!(len > 0.0);
}

#[test]
fn test_cross_parallel() {
    let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
    let parallel = v * 2.0;
    let result = v.cross(parallel);
    assert!(result.x.abs() < 1e-6);
    assert!(result.y.abs() < 1e-6);
    assert!(result.z.abs() < 1e-6);
}

#[test]
fn test_cross_antiparallel() {
    let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
    let antiparallel = v * -1.0;
    let result = v.cross(antiparallel);
    assert!(result.x.abs() < 1e-6);
    assert!(result.y.abs() < 1e-6);
    assert!(result.z.abs() < 1e-6);
}

#[test]
fn test_cross_basis_vectors() {
    let x = XYZ::<f32>::X;
    let y = XYZ::<f32>::Y;
    let z = XYZ::<f32>::Z;
    assert_eq!(x.cross(y), z);
    assert_eq!(y.cross(z), x);
    assert_eq!(z.cross(x), y);
}

#[test]
fn test_scalar_multiply_zero() {
    let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
    let result = v * 0.0;
    assert_eq!(result, XYZ::ZERO);
}

#[test]
fn test_add_zero() {
    let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
    let result = v + XYZ::ZERO;
    assert_eq!(result, v);
}

#[test]
fn test_subtract_self() {
    let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
    let result = v - v;
    assert_eq!(result, XYZ::ZERO);
}

#[test]
fn test_unit_vector_length() {
    let x = XYZ::<f32>::X;
    let y = XYZ::<f32>::Y;
    let z = XYZ::<f32>::Z;
    assert!((x.length() - 1.0).abs() < 1e-6);
    assert!((y.length() - 1.0).abs() < 1e-6);
    assert!((z.length() - 1.0).abs() < 1e-6);
}

#[test]
fn test_double_negation() {
    let v = XYZ::<f32>::new(1.0, 2.0, 3.0);
    let result = -(-v);
    assert_eq!(result, v);
}

#[test]
#[should_panic(expected = "XYZ index out of bounds")]
fn invalid_index_cannot_silently_read_z() {
    let value = XYZ::new(1.0_f64, 2.0, 3.0);
    let _ = value[3];
}

#[test]
#[should_panic(expected = "XYZ index out of bounds")]
fn invalid_index_cannot_silently_overwrite_z() {
    let mut value = XYZ::new(1.0_f64, 2.0, 3.0);
    value[usize::MAX] = 8.0;
}
