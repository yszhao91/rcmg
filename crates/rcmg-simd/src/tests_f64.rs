//! 原向量合同测试，未削弱断言。
use crate::F64x2;

// ========== F64x2 测试 ==========
#[test]
fn test_f64x2_new() {
    let v = F64x2::new(1.0, 2.0);
    let arr = v.to_array();
    assert_eq!(arr, [1.0, 2.0]);
}

#[test]
fn test_f64x2_splat() {
    let v = F64x2::splat(5.0);
    let arr = v.to_array();
    assert_eq!(arr, [5.0, 5.0]);
}

#[test]
fn test_f64x2_add() {
    let a = F64x2::new(1.0, 2.0);
    let b = F64x2::new(3.0, 4.0);
    let c = a + b;
    let arr = c.to_array();
    assert_eq!(arr, [4.0, 6.0]);
}

#[test]
fn test_f64x2_sub() {
    let a = F64x2::new(5.0, 7.0);
    let b = F64x2::new(3.0, 4.0);
    let c = a - b;
    let arr = c.to_array();
    assert_eq!(arr, [2.0, 3.0]);
}

#[test]
fn test_f64x2_mul() {
    let a = F64x2::new(2.0, 3.0);
    let b = F64x2::new(4.0, 5.0);
    let c = a * b;
    let arr = c.to_array();
    assert_eq!(arr, [8.0, 15.0]);
}

#[test]
fn test_f64x2_div() {
    let a = F64x2::new(8.0, 15.0);
    let b = F64x2::new(2.0, 3.0);
    let c = a / b;
    let arr = c.to_array();
    assert!((arr[0] - 4.0).abs() < 1e-10);
    assert!((arr[1] - 5.0).abs() < 1e-10);
}

#[test]
fn test_f64x2_dot() {
    let a = F64x2::new(1.0, 2.0);
    let b = F64x2::new(3.0, 4.0);
    let dot = a.dot(b);
    assert!((dot - (1.0 * 3.0 + 2.0 * 4.0)).abs() < 1e-10);
}

#[test]
fn test_f64x2_sqrt() {
    let a = F64x2::new(4.0, 9.0);
    let b = a.sqrt();
    let arr = b.to_array();
    assert!((arr[0] - 2.0).abs() < 1e-10);
    assert!((arr[1] - 3.0).abs() < 1e-10);
}

#[test]
fn test_f64x2_extract() {
    let v = F64x2::new(1.0, 2.0);
    assert_eq!(v.extract(0), 1.0);
    assert_eq!(v.extract(1), 2.0);
}

#[test]
fn test_f64x2_mul_add() {
    let a = F64x2::new(2.0, 3.0);
    let b = F64x2::new(4.0, 5.0);
    let c = F64x2::new(1.0, 2.0);
    let result = a.mul_add(b, c);
    let arr = result.to_array();
    assert_eq!(arr[0], 2.0 * 4.0 + 1.0);
    assert_eq!(arr[1], 3.0 * 5.0 + 2.0);
}
