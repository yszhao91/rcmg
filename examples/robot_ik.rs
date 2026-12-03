//! 机器人逆向运动学（IK）求解示例
//!
//! 演示如何使用 rcmg-robot 库求解 3 自由度机械臂的逆向运动学问题。

use rcmg_core::XYZ;
use rcmg_robot::kinematics::{Joint, JointType, KinematicChain};

fn main() {
    println!("=== 机器人逆向运动学示例 ===\n");

    // 创建 3 自由度机械臂（3R 配置）
    let mut chain = KinematicChain::new();

    // 关节 1：绕 Z 轴旋转，连杆长度 1.0
    chain.add_joint(Joint::new(
        JointType::Revolute,
        XYZ::new(0.0, 0.0, 1.0),
        1.0,
    ));

    // 关节 2：绕 Z 轴旋转，连杆长度 1.0
    chain.add_joint(Joint::new(
        JointType::Revolute,
        XYZ::new(0.0, 0.0, 1.0),
        1.0,
    ));

    // 关节 3：绕 Z 轴旋转，连杆长度 0.5
    chain.add_joint(Joint::new(
        JointType::Revolute,
        XYZ::new(0.0, 0.0, 1.0),
        0.5,
    ));

    println!("机械臂配置：");
    println!("  - 3 个旋转关节（3R）");
    println!("  - 连杆长度：1.0, 1.0, 0.5");
    println!("  - 总长度：2.5\n");

    // 目标位置
    let target = XYZ::new(1.5, 1.5, 0.0);
    println!(
        "目标位置：({:.2}, {:.2}, {:.2})",
        target.x, target.y, target.z
    );

    // 初始关节角度（全为 0）
    let q_init = vec![0.0, 0.0, 0.0];

    // 求解 IK
    println!("\n求解逆向运动学...");
    let max_iter = 200;
    let tolerance = 0.01;
    let damping = 0.01;

    match chain.inverse_kinematics(&target, &q_init, max_iter, tolerance, damping) {
        Some(q_solution) => {
            println!("✓ 找到解：");
            println!(
                "  关节角度：[{:.3}, {:.3}, {:.3}] rad",
                q_solution[0], q_solution[1], q_solution[2]
            );
            println!(
                "  关节角度：[{:.1}°, {:.1}°, {:.1}°]",
                q_solution[0].to_degrees(),
                q_solution[1].to_degrees(),
                q_solution[2].to_degrees()
            );

            // 验证解
            let actual_pos = chain.end_effector_position(&q_solution);
            let error = ((target.x - actual_pos.x).powi(2)
                + (target.y - actual_pos.y).powi(2)
                + (target.z - actual_pos.z).powi(2))
            .sqrt();

            println!("\n验证：");
            println!(
                "  实际位置：({:.3}, {:.3}, {:.3})",
                actual_pos.x, actual_pos.y, actual_pos.z
            );
            println!("  误差：{:.6} m", error);

            if error < tolerance {
                println!("  ✓ 解有效（误差 < {:.3}）", tolerance);
            } else {
                println!("  ✗ 解无效（误差 > {:.3}）", tolerance);
            }
        }
        None => {
            println!("✗ 未找到解（可能目标超出工作空间）");
            let dist = (target.x.powi(2) + target.y.powi(2) + target.z.powi(2)).sqrt();
            println!("  提示：目标距离原点 {:.2} m，最大可达距离 2.5 m", dist);
        }
    }

    // 测试多个目标位置
    println!("\n=== 测试多个目标位置 ===\n");
    let test_targets = [
        XYZ::new(2.0, 0.0, 0.0), // 正前方
        XYZ::new(0.0, 2.0, 0.0), // 正左方
        XYZ::new(1.0, 1.0, 0.0), // 对角线
        XYZ::new(3.0, 0.0, 0.0), // 超出范围
    ];

    for (i, target) in test_targets.iter().enumerate() {
        print!(
            "目标 {}: ({:.1}, {:.1}, {:.1}) -> ",
            i + 1,
            target.x,
            target.y,
            target.z
        );

        match chain.inverse_kinematics(target, &q_init, max_iter, tolerance, damping) {
            Some(q) => {
                let pos = chain.end_effector_position(&q);
                let err = ((target.x - pos.x).powi(2)
                    + (target.y - pos.y).powi(2)
                    + (target.z - pos.z).powi(2))
                .sqrt();
                println!(
                    "✓ 解：[{:.1}°, {:.1}°, {:.1}°], 误差 {:.4} m",
                    q[0].to_degrees(),
                    q[1].to_degrees(),
                    q[2].to_degrees(),
                    err
                );
            }
            None => {
                println!("✗ 无解");
            }
        }
    }
}
