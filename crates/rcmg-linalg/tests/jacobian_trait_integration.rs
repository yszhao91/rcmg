//! 集成测试：验证所有 Jacobian 类型实现了统一的 trait

use rcmg_core::Mat3;
use rcmg_linalg::{Jacobian3, Jacobian6, JacobianMatrix};

#[test]
fn test_jacobian3_trait() {
    let j = Jacobian3::new(Mat3::identity(), Mat3::identity());

    // 验证 trait 方法
    assert_eq!(j.rows(), 6);
    assert_eq!(j.cols(), 3);
    assert_eq!(j.size(), 18);
    assert!(!j.is_square());
}

#[test]
fn test_jacobian6_trait() {
    let j = Jacobian6::zero();

    // 验证 trait 方法
    assert_eq!(j.rows(), 6);
    assert_eq!(j.cols(), 6);
    assert_eq!(j.size(), 36);
    assert!(j.is_square());
}

#[test]
fn test_generic_function() {
    // 测试泛型函数可以接受任何实现了 JacobianMatrix 的类型
    fn print_dimensions<J: JacobianMatrix>(j: &J) -> (usize, usize) {
        (j.rows(), j.cols())
    }

    let j3 = Jacobian3::zero();
    let j6 = Jacobian6::zero();

    assert_eq!(print_dimensions(&j3), (6, 3));
    assert_eq!(print_dimensions(&j6), (6, 6));
}

#[test]
fn test_trait_object() {
    // 测试可以使用 trait object
    let j3 = Jacobian3::zero();
    let j6 = Jacobian6::zero();

    let jacobians: Vec<&dyn JacobianMatrix> = vec![&j3, &j6];

    assert_eq!(jacobians[0].rows(), 6);
    assert_eq!(jacobians[0].cols(), 3);
    assert_eq!(jacobians[1].rows(), 6);
    assert_eq!(jacobians[1].cols(), 6);
}
