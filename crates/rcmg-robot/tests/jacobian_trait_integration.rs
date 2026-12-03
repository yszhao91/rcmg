//! 跨模块集成测试：验证不同模块的 Jacobian 类型都实现了统一的 trait

use rcmg_linalg::JacobianMatrix;
use rcmg_robot::RobotJacobian;

#[test]
fn test_robot_jacobian_trait() {
    let j = RobotJacobian::new(3);

    // 验证 trait 方法
    assert_eq!(j.rows(), 6);
    assert_eq!(j.cols(), 3);
    assert_eq!(j.size(), 18);
    assert!(!j.is_square());
}

#[test]
fn test_robot_jacobian_6dof() {
    let j = RobotJacobian::new(6);

    // 6 自由度机器人的雅可比矩阵是方阵
    assert_eq!(j.rows(), 6);
    assert_eq!(j.cols(), 6);
    assert!(j.is_square());
}

#[test]
fn test_generic_function_with_robot_jacobian() {
    // 测试泛型函数可以接受 RobotJacobian
    fn analyze_jacobian<J: JacobianMatrix>(j: &J) -> String {
        if j.is_square() {
            format!("Square matrix: {}×{}", j.rows(), j.cols())
        } else {
            format!("Rectangular matrix: {}×{}", j.rows(), j.cols())
        }
    }

    let j3 = RobotJacobian::new(3);
    let j6 = RobotJacobian::new(6);

    assert_eq!(analyze_jacobian(&j3), "Rectangular matrix: 6×3");
    assert_eq!(analyze_jacobian(&j6), "Square matrix: 6×6");
}
