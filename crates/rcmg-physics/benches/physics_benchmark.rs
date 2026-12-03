use rcmg_core::XYZ;
use rcmg_physics::{PhysicsWorld, RigidBody};
use std::time::Instant;

fn main() {
    println!("=== Physics Engine Benchmark ===\n");

    // Benchmark 1: 100 bodies
    benchmark_n_bodies(100, 100);

    // Benchmark 2: 500 bodies
    benchmark_n_bodies(500, 100);

    // Benchmark 3: 1000 bodies
    benchmark_n_bodies(1000, 100);

    // Benchmark 4: Stability test with 100 bodies over 1000 steps
    stability_test(100, 1000);
}

fn benchmark_n_bodies(n: usize, steps: usize) {
    println!("Benchmark: {} bodies, {} steps", n, steps);

    let mut world = PhysicsWorld::new();
    world.gravity = XYZ::new(0.0, -9.8, 0.0);

    // 创建 n 个刚体，排列成网格
    let grid_size = (n as f32).sqrt().ceil() as usize;
    for i in 0..n {
        let mut body = RigidBody::new(1.0);
        let x = (i % grid_size) as f32 * 3.0;
        let y = (i / grid_size) as f32 * 3.0 + 10.0;
        let z = 0.0;
        body.position = XYZ::new(x, y, z);
        body.linear_damping = 0.01;
        world.add_body(body);
    }

    // 预热
    for _ in 0..10 {
        world.step(0.016);
    }

    // 基准测试
    let start = Instant::now();
    for _ in 0..steps {
        world.step(0.016);
    }
    let elapsed = start.elapsed();

    let total_ms = elapsed.as_secs_f64() * 1000.0;
    let avg_ms = total_ms / steps as f64;
    let fps = 1000.0 / avg_ms;

    // 统计休眠刚体
    let sleeping_count = world.bodies.iter().filter(|b| b.is_sleeping()).count();
    let awake_count = world.bodies.iter().filter(|b| !b.is_sleeping()).count();

    println!("  Total time: {:.2} ms", total_ms);
    println!("  Avg step time: {:.3} ms", avg_ms);
    println!("  Equivalent FPS: {:.1}", fps);
    println!(
        "  Bodies: {} sleeping, {} awake",
        sleeping_count, awake_count
    );
    println!("  Total energy: {:.2}\n", world.total_energy());
}

fn stability_test(n: usize, steps: usize) {
    println!("Stability test: {} bodies, {} steps", n, steps);

    let mut world = PhysicsWorld::new();
    world.gravity = XYZ::new(0.0, -9.8, 0.0);

    // 添加地面（静态刚体）
    let mut ground = RigidBody::new_static();
    ground.position = XYZ::new(0.0, -2.0, 0.0); // 地面在 y = -2
    world.add_body(ground);

    // 创建动态刚体
    let grid_size = (n as f32).sqrt().ceil() as usize;
    for i in 0..n {
        let mut body = RigidBody::new(1.0);
        let x = (i % grid_size) as f32 * 3.0;
        let y = (i / grid_size) as f32 * 3.0 + 5.0; // 降低初始高度
        let z = 0.0;
        body.position = XYZ::new(x, y, z);
        body.linear_damping = 0.01;
        world.add_body(body);
    }

    let initial_energy = world.total_energy();
    let mut max_velocity = 0.0f32;
    let mut nan_detected = false;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;

    for step in 0..steps {
        world.step(0.016);

        // 检查数值稳定性（跳过地面刚体）
        for body in world.bodies.iter().skip(1) {
            let v = body.velocity.length();
            if v.is_nan() || v.is_infinite() {
                nan_detected = true;
                println!("  ERROR: NaN/Inf detected at step {}", step);
                break;
            }
            max_velocity = max_velocity.max(v);
            min_y = min_y.min(body.position.y);
            max_y = max_y.max(body.position.y);
        }

        if nan_detected {
            break;
        }
    }

    let final_energy = world.total_energy();
    let energy_change = final_energy - initial_energy;
    let energy_drift_percent = (energy_change / initial_energy.max(1.0)).abs() * 100.0;

    println!("  Initial energy: {:.2} J", initial_energy);
    println!("  Final energy: {:.2} J", final_energy);
    println!(
        "  Energy change: {:.2} J ({:.2}%)",
        energy_change, energy_drift_percent
    );
    println!("  Max velocity: {:.2} m/s", max_velocity);
    println!("  Y range: [{:.2}, {:.2}]", min_y, max_y);
    println!(
        "  Stability: {}",
        if nan_detected { "FAILED" } else { "PASSED" }
    );

    // 能量应该减少（由于阻尼和碰撞耗散）
    if energy_change < 0.0 && energy_drift_percent < 50.0 {
        println!("  Energy conservation: GOOD (dissipation expected)\n");
    } else if energy_change < 0.0 {
        println!("  Energy conservation: ACCEPTABLE (high dissipation)\n");
    } else {
        println!("  WARNING: Energy increased (unexpected!)\n");
    }
}
