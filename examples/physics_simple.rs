//! 物理仿真基础示例
//!
//! 演示如何使用 rcmg-physics 库进行刚体动力学计算。

use rcmg_core::XYZ;
use rcmg_physics::RigidBody;

fn main() {
    println!("=== 物理仿真基础示例 ===\n");

    // 创建刚体（质量 1kg）
    let mut body = RigidBody::new(1.0);
    body.position = XYZ::new(0.0, 10.0, 0.0); // 初始位置：高度 10m

    println!("初始状态：");
    println!(
        "  - 位置：({:.2}, {:.2}, {:.2}) m",
        body.position.x, body.position.y, body.position.z
    );
    println!(
        "  - 速度：({:.2}, {:.2}, {:.2}) m/s",
        body.velocity.x, body.velocity.y, body.velocity.z
    );
    println!("  - 质量：{:.2} kg", body.mass);
    println!();

    // 施加重力
    let gravity = XYZ::new(0.0, -9.81, 0.0);
    let dt = 1.0 / 60.0; // 60 FPS

    println!("仿真参数：");
    println!("  - 重力加速度：{:.2} m/s²", gravity.y);
    println!(
        "  - 时间步长：{:.4} s（每秒 60 个积分步，不代表渲染帧率）",
        dt
    );
    println!("  - 原刚体线性阻尼：{:.4} /s\n", body.linear_damping);

    // 仿真自由落体
    println!("=== 带原默认阻尼的重力积分 ===\n");
    println!("时间(s) | 高度(m) | 速度(m/s) | 动能(J) | 势能(J) | 总能量(J)");
    println!("--------|---------|-----------|---------|---------|----------");

    let total_time: f32 = 1.0; // 请求仿真 1 秒
    let steps = (total_time / dt).round() as usize;
    let actual_time = steps as f32 * dt;

    for step in 0..=steps {
        let time = step as f32 * dt;

        // 每 10 帧输出一次
        if step % 10 == 0 {
            let ke = 0.5 * body.mass * body.velocity.length_squared();
            let pe = body.mass * 9.81 * body.position.y;
            let total_energy = ke + pe;

            println!(
                "{:6.2}  | {:7.3} | {:9.3} | {:7.3} | {:7.3} | {:8.3}",
                time, body.position.y, body.velocity.y, ke, pe, total_energy
            );
        }

        // 更新物理状态
        if step < steps {
            body.apply_force(gravity * body.mass);
            body.integrate(dt);
        }
    }

    // 理论值对比
    println!("\n=== 无阻尼连续解参考（差异包含阻尼与离散步误差）===\n");
    println!("实际步数：{steps}，实际时间：{actual_time:.6} s");
    let t = actual_time;
    let v0 = 0.0;
    let h0 = 10.0;
    let g = 9.81;

    let theoretical_velocity = v0 - g * t;
    let theoretical_height = h0 + v0 * t - 0.5 * g * t * t;

    let actual_velocity = body.velocity.y;
    let actual_height = body.position.y;

    println!("速度：");
    println!("  - 理论值：{:.3} m/s", theoretical_velocity);
    println!("  - 仿真值：{:.3} m/s", actual_velocity);
    println!(
        "  - 误差：{:.3} m/s ({:.2}%)\n",
        (actual_velocity - theoretical_velocity).abs(),
        (actual_velocity - theoretical_velocity).abs() / theoretical_velocity.abs() * 100.0
    );

    println!("高度：");
    println!("  - 理论值：{:.3} m", theoretical_height);
    println!("  - 仿真值：{:.3} m", actual_height);
    println!(
        "  - 误差：{:.3} m ({:.2}%)",
        (actual_height - theoretical_height).abs(),
        (actual_height - theoretical_height).abs() / theoretical_height * 100.0
    );
}
