//! 原四路浮点合同测试，未削弱断言。
use crate::F32x4;
use core::ops::{Add, Mul};

#[test]
fn test_f32x4_new() {
    let v = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let arr = v.to_array();
    assert_eq!(arr, [1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn test_f32x4_splat() {
    let v = F32x4::splat(5.0);
    let arr = v.to_array();
    assert_eq!(arr, [5.0, 5.0, 5.0, 5.0]);
}

#[test]
fn test_f32x4_add() {
    let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let b = F32x4::new(5.0, 6.0, 7.0, 8.0);
    let c = a.add(b);
    let arr = c.to_array();
    assert_eq!(arr, [6.0, 8.0, 10.0, 12.0]);
}

#[test]
fn test_f32x4_mul() {
    let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let b = F32x4::new(2.0, 3.0, 4.0, 5.0);
    let c = a.mul(b);
    let arr = c.to_array();
    assert_eq!(arr, [2.0, 6.0, 12.0, 20.0]);
}

#[test]
fn test_f32x4_dot() {
    let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let b = F32x4::new(5.0, 6.0, 7.0, 8.0);
    let dot = a.dot(b);
    assert_eq!(dot, 1.0 * 5.0 + 2.0 * 6.0 + 3.0 * 7.0 + 4.0 * 8.0);
}

#[test]
fn test_f32x4_extract() {
    let v = F32x4::new(1.0, 2.0, 3.0, 4.0);
    assert_eq!(v.extract(0), 1.0);
    assert_eq!(v.extract(1), 2.0);
    assert_eq!(v.extract(2), 3.0);
    assert_eq!(v.extract(3), 4.0);
}

#[test]
fn test_f32x4_unpacklo() {
    let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let b = F32x4::new(5.0, 6.0, 7.0, 8.0);
    let c = a.unpacklo(b);
    let arr = c.to_array();
    assert_eq!(arr, [1.0, 5.0, 2.0, 6.0]);
}

#[test]
fn test_f32x4_unpackhi() {
    let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let b = F32x4::new(5.0, 6.0, 7.0, 8.0);
    let c = a.unpackhi(b);
    let arr = c.to_array();
    assert_eq!(arr, [3.0, 7.0, 4.0, 8.0]);
}

#[test]
fn test_f32x4_movelh() {
    let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let b = F32x4::new(5.0, 6.0, 7.0, 8.0);
    let c = a.movelh(b);
    let arr = c.to_array();
    assert_eq!(arr, [1.0, 2.0, 5.0, 6.0]);
}

#[test]
fn test_f32x4_movehl() {
    let a = F32x4::new(1.0, 2.0, 3.0, 4.0);
    let b = F32x4::new(5.0, 6.0, 7.0, 8.0);
    let c = a.movehl(b);
    let arr = c.to_array();
    assert_eq!(arr, [7.0, 8.0, 3.0, 4.0]);
}
