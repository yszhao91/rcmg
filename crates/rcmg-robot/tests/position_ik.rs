//! 公共位置IK必须真实收敛，不能让None分支或优化器驻点伪装成功。
use rcmg_core::XYZ;
use rcmg_robot::kinematics::{Joint, JointType, KinematicChain};

fn arm() -> KinematicChain {
    let mut chain = KinematicChain::new();
    for length in [1., 1., 0.5] {
        chain.add_joint(Joint::from_dh(JointType::Revolute, length, 0., 0., 0.));
    }
    chain
}
fn planar(q: &[f64]) -> XYZ<f64> {
    // 独立三连杆平面解析式，不调用待测FK重复验证同一实现。
    XYZ::new(
        q[0].cos() + (q[0] + q[1]).cos() + 0.5 * (q[0] + q[1] + q[2]).cos(),
        q[0].sin() + (q[0] + q[1]).sin() + 0.5 * (q[0] + q[1] + q[2]).sin(),
        0.,
    )
}
#[test]
fn reachable_positions_converge_with_the_documented_iteration_budget() {
    let chain = arm();
    for (target, seed) in [
        (XYZ::new(1.5, 1.5, 0.), vec![0., 0., 0.]),
        (XYZ::new(0., 2., 0.), vec![0., 0., 0.]),
        (XYZ::new(2., 0., 0.), vec![0.3, -0.4, 0.2]),
        (XYZ::new(1., 1., 0.), vec![0., 0., 0.]),
    ] {
        let q = chain
            .inverse_kinematics(&target, &seed, 200, 1e-6, 0.01)
            .expect("可达示例必须收敛");
        assert_eq!(q.len(), 3);
        assert!(q.iter().all(|v| v.is_finite()));
        assert!(
            (planar(&q) - target).length() < 1e-6,
            "target={target:?}, q={q:?}"
        );
    }
}
#[test]
fn singular_seed_is_not_a_false_solution_and_explicit_bent_seed_can_succeed() {
    let chain = arm();
    let target = XYZ::new(2., 0., 0.);
    assert!(
        chain
            .inverse_kinematics(&target, &[0., 0., 0.], 200, 1e-6, 0.01)
            .is_none()
    );
    let q = chain
        .inverse_kinematics(&target, &[0.3, -0.4, 0.2], 200, 1e-6, 0.01)
        .expect("同一目标的显式非奇异初值");
    assert!((planar(&q) - target).length() < 1e-6);
    assert!(
        chain
            .inverse_kinematics(&XYZ::new(3., 0., 0.), &[0.3, -0.4, 0.2], 200, 1e-6, 0.01)
            .is_none()
    );
}
#[test]
fn malformed_configuration_rejects_without_panicking_or_success() {
    let chain = arm();
    let target = XYZ::new(2.5, 0., 0.);
    for seed in [
        vec![],
        vec![0., 0.],
        vec![0., 0., 0., 0.],
        vec![f64::NAN, 0., 0.],
    ] {
        assert!(
            chain
                .inverse_kinematics(&target, &seed, 200, 1e-6, 0.01)
                .is_none()
        );
    }
    for damping in [f64::NAN, -1., f64::INFINITY] {
        assert!(
            chain
                .inverse_kinematics(&target, &[0.; 3], 200, 1e-6, damping)
                .is_none()
        );
    }
}
#[test]
fn fixed_and_prismatic_joint_parameters_remain_physical_metres() {
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Fixed, 0.3, 0., 0.2, 0.));
    chain.add_joint(Joint::from_dh(JointType::Prismatic, 0., 0., 0., 0.));
    let q = chain
        .inverse_kinematics(&XYZ::new(0.3, 0., 0.7), &[0.], 100, 1e-8, 0.01)
        .expect("棱柱目标");
    assert!((q[0] - 0.5).abs() < 1e-8);
}

#[test]
fn fixed_only_chain_checks_position_without_an_empty_optimization_problem() {
    let mut chain = KinematicChain::new();
    chain.add_joint(Joint::from_dh(JointType::Fixed, 0.3, 0., 0.2, 0.));
    assert_eq!(
        chain.inverse_kinematics(&XYZ::new(0.3, 0., 0.2), &[], 10, 1e-6, 0.01),
        Some(vec![])
    );
    assert!(
        chain
            .inverse_kinematics(&XYZ::new(0.3, 0., 0.5), &[], 10, 1e-6, 0.01)
            .is_none()
    );
    assert!(
        chain
            .inverse_kinematics(&XYZ::new(0.3, 0., 0.2), &[], 0, 1e-6, 0.01)
            .is_none()
    );
}
