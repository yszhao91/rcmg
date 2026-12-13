use super::*;
extern crate alloc;
use alloc::vec;

#[test]
fn test_joint_creation() {
    let joint = Joint::new(JointType::Revolute, XYZ::new(0.0, 0.0, 1.0), 1.0);
    assert_eq!(joint.joint_type, JointType::Revolute);
    assert_eq!(joint.length, 1.0);
}

#[test]
fn test_dh_transform() {
    let joint = Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0);
    let transform = joint.dh_transform(0.0);

    // 零角度时应该是单位矩阵加上 x 方向平移
    assert!((transform.x_axis.x - 1.0).abs() < 1e-10);
    assert!((transform.y_axis.y - 1.0).abs() < 1e-10);
    assert!((transform.z_axis.z - 1.0).abs() < 1e-10);
    assert!((transform.w_axis.x - 1.0).abs() < 1e-10);
}

#[test]
fn test_kinematic_chain() {
    let mut chain = KinematicChain::new();
    // 此例专门保留原描述构造器的零DH语义；不是有长度DH链的IK夹具。
    chain.add_joint(Joint::new(JointType::Revolute, XYZ::new(0., 0., 1.), 1.));
    chain.add_joint(Joint::new(JointType::Revolute, XYZ::new(0., 0., 1.), 1.));

    assert_eq!(chain.dof(), 2);

    let angles = vec![0.0, 0.0];
    let pos = chain.end_effector_position(&angles);

    // 零角度时，末端应该在 x 轴上
    assert!(pos.x.abs() < 1e-10);
    assert!(pos.y.abs() < 1e-10);
}

#[test]
fn test_forward_kinematics_2dof() {
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));

    // 测试零角度
    let angles = vec![0.0, 0.0];
    let pos = chain.end_effector_position(&angles);
    assert!((pos.x - 2.0).abs() < 1e-10);
    assert!(pos.y.abs() < 1e-10);

    // 测试 90 度
    let angles = vec![core::f64::consts::FRAC_PI_2, 0.0];
    let pos = chain.end_effector_position(&angles);
    assert!(pos.x.abs() < 1e-10);
    assert!((pos.y - 2.0).abs() < 1e-10);
}

#[test]
fn test_prismatic_joint() {
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Prismatic, 0.0, 0.0, 0.0, 0.0));

    let displacement = vec![1.5];
    let pos = chain.end_effector_position(&displacement);
    assert!((pos.z - 1.5).abs() < 1e-10);
}

#[test]
fn test_fixed_joint() {
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Fixed, 1.0, 0.0, 0.0, 0.0));
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));

    assert_eq!(chain.dof(), 1);

    let angles = vec![0.0];
    let pos = chain.end_effector_position(&angles);
    assert!((pos.x - 2.0).abs() < 1e-10);
}

#[test]
fn test_inverse_kinematics_2dof() {
    // 创建 2 自由度平面机械臂
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));

    // 目标位置（在工作空间内）
    let target = XYZ::new(1.5, 0.5, 0.0);
    let q_init = vec![0.5, 0.5]; // 更好的初始猜测

    let q = chain
        .inverse_kinematics(&target, &q_init, 200, 5e-3, 0.005)
        .expect("合法DH目标必须求解");
    assert!((chain.end_effector_position(&q) - target).length() < 5e-3);
}

#[test]
fn test_inverse_kinematics_simple() {
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));

    let target = XYZ::new(1.0, 1.0, 0.0);
    let q_init = vec![0.5, 0.5];

    let q = chain
        .inverse_kinematics_simple(&target, &q_init)
        .expect("简单位置IK必须求解");
    assert!((chain.end_effector_position(&q) - target).length() < 1e-3);
}

#[test]
fn test_inverse_kinematics_unreachable() {
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));
    chain.add_joint(Joint::from_dh(JointType::Revolute, 1.0, 0.0, 0.0, 0.0));

    // 目标位置超出工作空间（最大距离为 2.0）
    let target = XYZ::new(3.0, 0.0, 0.0);
    let q_init = vec![0.0, 0.0];

    assert!(
        chain
            .inverse_kinematics(&target, &q_init, 50, 1e-3, 0.01)
            .is_none()
    );
}
