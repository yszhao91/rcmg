//! 原DH三连杆的位置IK：真实成功、奇异初值与解析不可达边界分别展示。
use rcmg_core::XYZ;
use rcmg_robot::kinematics::{Joint, JointType, KinematicChain};
use std::error::Error;
const LENGTHS: [f64; 3] = [1., 1., 0.5];
const TOLERANCE_M: f64 = 1e-6;
fn main() -> Result<(), Box<dyn Error>> {
    let mut chain = KinematicChain::new();
    for length in LENGTHS {
        chain.add_joint(Joint::from_dh(JointType::Revolute, length, 0., 0., 0.));
    }
    println!("RCMG 三连杆位置IK：DH长度m，旋转rad，位置容差{TOLERANCE_M}m");
    println!("复用Optim自适应LM和Calculus中心差分；不约束姿态、不自动扰动初值。");
    let zero = [0.; 3];
    let bent = [0.3, -0.4, 0.2];
    for (label, target, initial) in [
        ("对角目标", XYZ::new(1.5, 1.5, 0.), zero),
        ("左侧目标", XYZ::new(0., 2., 0.), zero),
        ("X轴目标，显式弯曲初值", XYZ::new(2., 0., 0.), bent),
        ("内侧目标", XYZ::new(1., 1., 0.), zero),
    ] {
        let q = chain
            .inverse_kinematics(&target, &initial, 200, TOLERANCE_M, 0.01)
            .ok_or_else(|| std::io::Error::other(format!("正常示例未达位置容差：{label}")))?;
        // 独立平面解析式，不重复调用待测FK作为唯一正确性判断。
        let theta = [q[0], q[0] + q[1], q[0] + q[1] + q[2]];
        let point = XYZ::new(
            (0..3).map(|i| LENGTHS[i] * theta[i].cos()).sum(),
            (0..3).map(|i| LENGTHS[i] * theta[i].sin()).sum(),
            0.,
        );
        let error = (point - target).length();
        if !error.is_finite() || error >= TOLERANCE_M {
            return Err(std::io::Error::other("独立位置验证失败").into());
        }
        println!(
            "[成功] {label}：target={target:?}; initial={initial:?}; q={q:?}; residual_m={error:.9}"
        );
    }
    let target = XYZ::new(2., 0., 0.);
    if chain
        .inverse_kinematics(&target, &zero, 200, TOLERANCE_M, 0.01)
        .is_some()
    {
        return Err(std::io::Error::other("奇异初值驻点不得伪装位置成功").into());
    }
    println!(
        "[预期未收敛] 同一X轴目标，完全伸直初值的梯度为零；上方显式弯曲初值已成功，因此None不证明目标不可达。"
    );
    let outside = XYZ::new(3., 0., 0.);
    assert!(outside.length() > LENGTHS.iter().sum::<f64>());
    if chain
        .inverse_kinematics(&outside, &bent, 200, TOLERANCE_M, 0.01)
        .is_some()
    {
        return Err(std::io::Error::other("超出本3R解析半径的目标不能成功").into());
    }
    println!("[预期拒绝] 3m目标超过本平面3R的2.5m解析半径；这份独立边界证据与数值None分开。");
    Ok(())
}
