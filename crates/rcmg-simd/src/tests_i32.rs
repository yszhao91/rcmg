//! 原向量合同测试，未削弱断言。
use crate::I32x4;

// ========== I32x4 测试 ==========
#[test]
fn test_i32x4_new() {
    let v = I32x4::new(1, 2, 3, 4);
    let arr = v.to_array();
    assert_eq!(arr, [1, 2, 3, 4]);
}

#[test]
fn test_i32x4_splat() {
    let v = I32x4::splat(5);
    let arr = v.to_array();
    assert_eq!(arr, [5, 5, 5, 5]);
}

#[test]
fn test_i32x4_add() {
    let a = I32x4::new(1, 2, 3, 4);
    let b = I32x4::new(5, 6, 7, 8);
    let c = a + b;
    let arr = c.to_array();
    assert_eq!(arr, [6, 8, 10, 12]);
}

#[test]
fn test_i32x4_sub() {
    let a = I32x4::new(10, 9, 8, 7);
    let b = I32x4::new(1, 2, 3, 4);
    let c = a - b;
    let arr = c.to_array();
    assert_eq!(arr, [9, 7, 5, 3]);
}

#[test]
fn test_i32x4_mul() {
    let a = I32x4::new(1, 2, 3, 4);
    let b = I32x4::new(2, 3, 4, 5);
    let c = a * b;
    let arr = c.to_array();
    assert_eq!(arr, [2, 6, 12, 20]);
}

#[test]
fn test_i32x4_extract() {
    let v = I32x4::new(1, 2, 3, 4);
    assert_eq!(v.extract(0), 1);
    assert_eq!(v.extract(1), 2);
    assert_eq!(v.extract(2), 3);
    assert_eq!(v.extract(3), 4);
}

#[test]
fn test_i32x4_horizontal_sum() {
    let v = I32x4::new(1, 2, 3, 4);
    assert_eq!(v.horizontal_sum(), 1 + 2 + 3 + 4);
}

#[test]
fn test_i32x4_max() {
    let a = I32x4::new(1, 5, 3, 7);
    let b = I32x4::new(2, 4, 6, 8);
    let c = a.max(b);
    let arr = c.to_array();
    assert_eq!(arr, [2, 5, 6, 8]);
}

#[test]
fn test_i32x4_min() {
    let a = I32x4::new(1, 5, 3, 7);
    let b = I32x4::new(2, 4, 6, 8);
    let c = a.min(b);
    let arr = c.to_array();
    assert_eq!(arr, [1, 4, 3, 7]);
}
