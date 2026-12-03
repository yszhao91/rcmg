//! 约束模块集成测试：验证 ConstraintJacobian 实现了统一的 trait

use rcmg_constraints::solver::jacobian::ConstraintJacobian;
use rcmg_core::XYZ;
use rcmg_linalg::JacobianMatrix;

type Vec3 = XYZ<f32>;

#[test]
fn test_constraint_jacobian_trait() {
    let j = ConstraintJacobian::point_to_point(
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
    );

    // 验证 trait 方法
    assert_eq!(j.rows(), 1); // 单个约束方程
    assert_eq!(j.cols(), 12); // 2 个刚体 × 6 自由度
    assert_eq!(j.size(), 12);
    assert!(!j.is_square());
}

#[test]
fn test_generic_function_with_constraint_jacobian() {
    // 测试泛型函数可以接受 ConstraintJacobian
    fn check_dimensions<J: JacobianMatrix>(j: &J) -> bool {
        j.rows() > 0 && j.cols() > 0
    }

    let j = ConstraintJacobian::point_to_point(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    );

    assert!(check_dimensions(&j));
}

#[test]
fn test_constraint_jacobian_properties() {
    let j = ConstraintJacobian {
        linear_a: Vec3::new(1.0, 0.0, 0.0),
        angular_a: Vec3::new(0.0, 0.0, 0.0),
        linear_b: Vec3::new(-1.0, 0.0, 0.0),
        angular_b: Vec3::new(0.0, 0.0, 0.0),
    };

    // ConstraintJacobian 永远不是方阵（1×12）
    assert!(!j.is_square());
    assert_eq!(j.rows(), 1);
    assert_eq!(j.cols(), 12);
}
