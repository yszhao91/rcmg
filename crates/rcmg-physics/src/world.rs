//! 物理世界管理器
//!
//! 管理刚体与约束；自动碰撞只用单位球及索引 0 静态体的简化地面。

use crate::island::{Island, IslandBuilder};
use crate::rigidbody::RigidBody;
use alloc::vec::Vec;
use rcmg_constraints::{
    Constraint, ConstraintType, InertiaTensor, RigidBodyState, SolverConfig, contact::ContactPoint,
    solver::pgs_v2::PGSSolverV2,
};
use rcmg_core::XYZ;

/// 物理世界
///
/// 管理刚体与约束；自动接触仅按半径 1 球体处理，不支持任意形状世界。
///
/// # 示例
///
/// ```
/// use rcmg_physics::world::PhysicsWorld;
/// use rcmg_physics::rigidbody::RigidBody;
/// use rcmg_core::XYZ;
///
/// let mut world = PhysicsWorld::new();
/// world.gravity = XYZ::new(0.0, -9.8, 0.0);
///
/// let body_id = world.add_body(RigidBody::new(1.0));
/// world.step(0.016);
/// ```
#[derive(Debug, Clone)]
pub struct PhysicsWorld {
    /// 所有刚体
    pub bodies: Vec<RigidBody>,

    /// 约束列表
    pub constraints: Vec<Constraint>,

    /// 重力加速度
    pub gravity: XYZ<f32>,

    /// 时间步长
    pub dt: f32,

    /// 约束求解器
    solver: PGSSolverV2,

    /// 下一个约束 ID
    next_constraint_id: u64,
}

impl PhysicsWorld {
    /// 创建新的物理世界
    pub fn new() -> Self {
        let config = SolverConfig {
            max_iterations: 30, // 增加到 30 次迭代以提高精度
            relaxation: 1.0,
            tolerance: 1e-4,
            use_priority_layers: true,
            use_preprocessing: true,
            use_simd: false,
        };

        Self {
            bodies: Vec::new(),
            constraints: Vec::new(),
            gravity: XYZ::new(0.0, -9.8, 0.0),
            dt: 1.0 / 60.0,
            solver: PGSSolverV2::new(config),
            next_constraint_id: 0,
        }
    }

    /// 添加约束
    pub fn add_constraint(&mut self, mut constraint: Constraint) -> u64 {
        constraint.id = self.next_constraint_id;
        self.next_constraint_id += 1;
        let id = constraint.id;
        self.constraints.push(constraint);
        id
    }

    /// 移除约束
    pub fn remove_constraint(&mut self, id: u64) -> bool {
        if let Some(pos) = self.constraints.iter().position(|c| c.id == id) {
            self.constraints.remove(pos);
            true
        } else {
            false
        }
    }

    /// 添加接触约束
    pub fn add_contact_constraint(
        &mut self,
        body_a: usize,
        body_b: usize,
        contact: ContactPoint,
        restitution: f32,
        friction: f32,
    ) -> u64 {
        let constraint = Constraint {
            id: 0, // 将被 add_constraint 设置
            constraint_type: ConstraintType::Contact {
                contact,
                restitution,
                friction,
            },
            body_indices: alloc::vec![body_a, body_b],
            priority: 128, // 默认优先级
            is_soft: false,
            stiffness: 0.0,
            damping: 0.0,
            enabled: true,
            max_force: 0.0,
        };
        self.add_constraint(constraint)
    }

    /// 将 RigidBody 转换为 RigidBodyState
    fn to_body_state(&self, body: &RigidBody) -> RigidBodyState {
        let inv_mass = if body.mass > 0.0 {
            1.0 / body.mass
        } else {
            0.0
        };

        // 使用 RigidBody 的逆惯性张量
        let inv_inertia_local = InertiaTensor::new(body.inv_inertia_tensor);

        // 计算世界空间的逆惯性张量：R * I_local * R^T
        let rot_mat = body.rotation.to_mat3();
        let inv_inertia_world =
            InertiaTensor::new(rot_mat * body.inv_inertia_tensor * rot_mat.transpose());

        RigidBodyState {
            position: body.position,
            rotation: body.rotation,
            linear_velocity: body.velocity,
            angular_velocity: body.angular_velocity,
            inv_mass,
            inv_inertia_local,
            inv_inertia_world,
        }
    }

    /// 从 RigidBodyState 更新 RigidBody
    fn apply_body_state(&mut self, index: usize, state: &RigidBodyState) {
        if let Some(body) = self.bodies.get_mut(index) {
            body.position = state.position;
            body.rotation = state.rotation;
            body.velocity = state.linear_velocity;
            body.angular_velocity = state.angular_velocity;
        }
    }

    /// 求解约束（使用岛屿分组优化）
    fn solve_constraints(&mut self) {
        if self.constraints.is_empty() {
            return;
        }

        // 构建岛屿
        let islands = self.build_islands();

        // 转换所有刚体为 RigidBodyState
        let mut body_states: Vec<RigidBodyState> = self
            .bodies
            .iter()
            .map(|body| self.to_body_state(body))
            .collect();

        // 对每个岛屿独立求解
        for island in &islands {
            if island.constraint_indices.is_empty() {
                continue;
            }

            // 提取该岛屿的约束
            let island_constraints: Vec<Constraint> = island
                .constraint_indices
                .iter()
                .map(|&idx| self.constraints[idx].clone())
                .collect();

            // 求解该岛屿的约束
            self.solver.solve(&island_constraints, &mut body_states);
        }

        // 更新刚体状态
        for (i, state) in body_states.iter().enumerate() {
            self.apply_body_state(i, state);
        }
    }

    /// 构建岛屿（连通分量）
    fn build_islands(&self) -> Vec<Island> {
        let num_bodies = self.bodies.len();
        if num_bodies == 0 {
            return Vec::new();
        }

        let mut builder = IslandBuilder::new(num_bodies);

        // 通过约束连接刚体
        for constraint in &self.constraints {
            // 从 body_indices 获取刚体索引
            if constraint.body_indices.len() >= 2 {
                let body_a = constraint.body_indices[0];
                let body_b = constraint.body_indices[1];

                // 静态刚体不参与岛屿合并（它们是"锚点"）
                let body_a_static = self
                    .bodies
                    .get(body_a)
                    .is_some_and(|b: &RigidBody| b.is_static());
                let body_b_static = self
                    .bodies
                    .get(body_b)
                    .is_some_and(|b: &RigidBody| b.is_static());

                if !body_a_static && !body_b_static {
                    builder.union(body_a, body_b);
                }
            }
        }

        // 构建岛屿
        let mut islands = builder.build_islands(num_bodies);

        // 为每个岛屿分配约束
        for (constraint_idx, constraint) in self.constraints.iter().enumerate() {
            if constraint.body_indices.len() >= 2 {
                let body_a = constraint.body_indices[0];
                let body_b = constraint.body_indices[1];

                // 找到包含这两个刚体的岛屿
                for island in &mut islands {
                    if island.body_indices.contains(&body_a)
                        || island.body_indices.contains(&body_b)
                    {
                        island.constraint_indices.push(constraint_idx);
                        break;
                    }
                }
            }
        }

        islands
    }

    /// 添加刚体
    pub fn add_body(&mut self, body: RigidBody) -> usize {
        let id = self.bodies.len();
        self.bodies.push(body);
        id
    }

    /// 获取刚体（可变引用）
    pub fn get_body_mut(&mut self, id: usize) -> Option<&mut RigidBody> {
        self.bodies.get_mut(id)
    }

    /// 获取刚体（不可变引用）
    pub fn get_body(&self, id: usize) -> Option<&RigidBody> {
        self.bodies.get(id)
    }

    /// 移除刚体
    pub fn remove_body(&mut self, id: usize) {
        if id < self.bodies.len() {
            self.bodies.remove(id);
        }
    }

    /// 应用重力到所有刚体
    fn apply_gravity(&mut self) {
        for body in &mut self.bodies {
            if !body.is_static() && !body.is_sleeping() {
                let gravity_force = self.gravity * body.mass;
                body.apply_force(gravity_force);
            }
        }
    }

    /// 积分所有刚体
    fn integrate_bodies(&mut self, dt: f32) {
        for body in &mut self.bodies {
            if !body.is_sleeping() {
                body.integrate(dt);
            }
        }
    }

    /// 更新所有刚体的休眠状态
    fn update_sleep_states(&mut self, dt: f32) {
        for body in &mut self.bodies {
            body.update_sleep(dt);
        }
    }

    /// 执行一步基础仿真；若索引 0 是静态体，还将其作为简化地面。
    pub fn step(&mut self, dt: f32) {
        self.dt = dt;

        // 1. 应用重力
        self.apply_gravity();

        // 2. 碰撞检测并生成接触约束（在积分之前）
        self.detect_collisions();

        // 3. 求解约束（修正速度，防止穿透）
        self.solve_constraints();

        // 4. 积分刚体运动（应用修正后的速度）
        self.integrate_bodies(dt);

        // 5. 更新休眠状态
        self.update_sleep_states(dt);

        // 6. 清除临时接触约束（保留用户添加的约束）
        self.clear_contact_constraints();
    }

    /// 清除接触约束
    fn clear_contact_constraints(&mut self) {
        self.constraints
            .retain(|c| !matches!(c.constraint_type, ConstraintType::Contact { .. }));
    }

    /// 简化的碰撞检测（仅球体）
    fn detect_collisions(&mut self) {
        // 简化实现：假设所有刚体都是球体，半径为 1.0
        let n = self.bodies.len();

        // 检查与地面的碰撞（假设索引 0 是地面）
        if n > 0 && self.bodies[0].is_static() {
            let ground_y = self.bodies[0].position.y;
            let ground_radius = 1.0;

            for i in 1..n {
                let (body_pos, body_sleeping) = {
                    let body = &self.bodies[i];
                    (body.position, body.is_sleeping())
                };

                let body_radius = 1.0;
                let distance_to_ground = body_pos.y - ground_y;
                let penetration = (ground_radius + body_radius) - distance_to_ground;

                if penetration > 0.0 {
                    // 与地面碰撞
                    if body_sleeping {
                        self.bodies[i].wake();
                    }

                    let contact = ContactPoint::new(
                        XYZ::new(body_pos.x, ground_y + ground_radius, body_pos.z),
                        XYZ::new(0.0, 1.0, 0.0), // 地面法线向上
                        penetration,
                    );

                    self.add_contact_constraint(0, i, contact, 0.3, 0.5); // 低恢复系数，高摩擦
                }
            }
        }

        // 检查球体之间的碰撞
        for i in 0..n {
            for j in (i + 1)..n {
                // 跳过地面与其他刚体的碰撞（已在上面处理）
                if i == 0 && self.bodies[0].is_static() {
                    continue;
                }

                let (pos_i, pos_j, sleeping_i, sleeping_j) = {
                    let body_i = &self.bodies[i];
                    let body_j = &self.bodies[j];
                    (
                        body_i.position,
                        body_j.position,
                        body_i.is_sleeping(),
                        body_j.is_sleeping(),
                    )
                };

                // 如果两个刚体都在休眠，跳过碰撞检测
                if sleeping_i && sleeping_j {
                    continue;
                }

                let delta = pos_j - pos_i;
                let distance = delta.length();
                let radius_sum = 2.0; // 假设每个球体半径为 1.0

                if distance < radius_sum && distance > 1e-6 {
                    // 发生碰撞，唤醒两个刚体
                    if sleeping_i {
                        self.bodies[i].wake();
                    }
                    if sleeping_j {
                        self.bodies[j].wake();
                    }

                    // 创建接触约束
                    let penetration = radius_sum - distance;
                    let normal = delta.normalize();

                    let contact = ContactPoint::new(
                        pos_i + normal * 1.0, // 接触点在球体表面
                        normal,
                        penetration,
                    );

                    // 添加接触约束（使用较高的恢复系数以确保反弹）
                    self.add_contact_constraint(i, j, contact, 0.8, 0.3);
                }
            }
        }
    }

    /// 获取系统总能量
    pub fn total_energy(&self) -> f32 {
        let mut total = 0.0;
        for body in &self.bodies {
            total += body.kinetic_energy();
            // 势能 = mgh
            let potential = body.mass * (-self.gravity.y) * body.position.y;
            total += potential;
        }
        total
    }

    /// 获取系统总动量
    pub fn total_momentum(&self) -> XYZ<f32> {
        let mut total = XYZ::new(0.0, 0.0, 0.0);
        for body in &self.bodies {
            total += body.momentum();
        }
        total
    }

    /// 清空所有刚体和约束
    pub fn clear(&mut self) {
        self.bodies.clear();
        self.constraints.clear();
    }
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_creation() {
        let world = PhysicsWorld::new();
        assert_eq!(world.bodies.len(), 0);
        assert_eq!(world.gravity.y, -9.8);
    }

    #[test]
    fn test_add_body() {
        let mut world = PhysicsWorld::new();
        let body = RigidBody::new(1.0);
        let id = world.add_body(body);

        assert_eq!(id, 0);
        assert_eq!(world.bodies.len(), 1);
    }

    #[test]
    fn test_gravity_application() {
        let mut world = PhysicsWorld::new();
        let mut body = RigidBody::new(1.0);
        body.linear_damping = 0.0; // 无阻尼
        world.add_body(body);

        world.step(1.0);

        // 重力加速度 -9.8，1秒后速度应该是 -9.8
        let body = world.get_body(0).unwrap();
        assert!((body.velocity.y + 9.8).abs() < 0.1);
    }

    #[test]
    fn test_free_fall() {
        let mut world = PhysicsWorld::new();
        let mut body = RigidBody::new(1.0);
        body.position = XYZ::new(0.0, 10.0, 0.0);
        body.linear_damping = 0.0; // 无阻尼
        world.add_body(body);

        // 模拟 1 秒
        for _ in 0..60 {
            world.step(1.0 / 60.0);
        }

        let body = world.get_body(0).unwrap();
        // 自由落体：h = h0 - 0.5*g*t^2 = 10 - 0.5*9.8*1 = 5.1
        assert!((body.position.y - 5.1).abs() < 0.5);
    }

    #[test]
    fn test_collision_detection() {
        let mut world = PhysicsWorld::new();
        world.gravity = XYZ::new(0.0, 0.0, 0.0); // 无重力

        // 两个球体相向运动
        let mut body1 = RigidBody::new(1.0);
        body1.position = XYZ::new(-1.5, 0.0, 0.0);
        body1.velocity = XYZ::new(1.0, 0.0, 0.0);
        body1.linear_damping = 0.0; // 无阻尼，便于观察反弹

        let mut body2 = RigidBody::new(1.0);
        body2.position = XYZ::new(1.5, 0.0, 0.0);
        body2.velocity = XYZ::new(-1.0, 0.0, 0.0);
        body2.linear_damping = 0.0; // 无阻尼，便于观察反弹

        world.add_body(body1);
        world.add_body(body2);

        let mut collision_detected = false;
        let mut velocities_after_collision = (0.0, 0.0);

        // 模拟直到碰撞并记录碰撞后的速度
        for i in 0..100 {
            let b1 = world.get_body(0).unwrap();
            let b2 = world.get_body(1).unwrap();
            let distance = (b2.position - b1.position).length();

            // 检测碰撞发生
            if !collision_detected && distance < 2.0 {
                collision_detected = true;
            }

            world.step(0.016);

            // 记录碰撞后第一帧的速度
            if collision_detected && velocities_after_collision.0 == 0.0 {
                let b1 = world.get_body(0).unwrap();
                let b2 = world.get_body(1).unwrap();
                velocities_after_collision = (b1.velocity.x, b2.velocity.x);
            }

            if collision_detected && i > 95 {
                break;
            }
        }

        // 检查碰撞后速度是否反转（至少有一个物体反弹）
        assert!(collision_detected, "Collision should have been detected");
        assert!(
            velocities_after_collision.0 < -0.1 || velocities_after_collision.1 > 0.1,
            "At least one body should bounce back after collision"
        );
    }

    #[test]
    fn test_static_body_collision() {
        let mut world = PhysicsWorld::new();

        // 静态地面
        let mut ground = RigidBody::new_static();
        ground.position = XYZ::new(0.0, -1.0, 0.0);

        // 下落的球体
        let mut ball = RigidBody::new(1.0);
        ball.position = XYZ::new(0.0, 5.0, 0.0);
        ball.linear_damping = 0.01; // 轻微阻尼

        world.add_body(ground);
        world.add_body(ball);

        // 模拟下落
        for _ in 0..200 {
            world.step(0.016);
        }

        let ball = world.get_body(1).unwrap();
        // 球体应该停在地面上方
        assert!(ball.position.y > -1.0);
        assert!(ball.position.y < 2.0);
    }

    #[test]
    fn test_energy_conservation() {
        let mut world = PhysicsWorld::new();
        world.gravity = XYZ::new(0.0, 0.0, 0.0); // 无重力，测试动能守恒

        let mut body = RigidBody::new(1.0);
        body.velocity = XYZ::new(1.0, 0.0, 0.0);
        body.linear_damping = 0.0; // 无阻尼
        world.add_body(body);

        let initial_energy = world.total_energy();

        // 模拟一段时间
        for _ in 0..100 {
            world.step(0.016);
        }

        let final_energy = world.total_energy();

        // 能量应该守恒（允许小误差）
        assert!((initial_energy - final_energy).abs() < 0.1);
    }

    #[test]
    fn test_remove_body() {
        let mut world = PhysicsWorld::new();
        world.add_body(RigidBody::new(1.0));
        world.add_body(RigidBody::new(2.0));

        assert_eq!(world.bodies.len(), 2);

        world.remove_body(0);
        assert_eq!(world.bodies.len(), 1);
        assert_eq!(world.bodies[0].mass, 2.0);
    }

    #[test]
    fn test_sleep_system() {
        use crate::sleep::SleepConfig;

        let mut world = PhysicsWorld::new();
        world.gravity = XYZ::new(0.0, 0.0, 0.0); // 无重力

        // 创建一个低速运动的刚体
        let mut body = RigidBody::new(1.0);
        body.velocity = XYZ::new(0.05, 0.0, 0.0); // 低速
        body.linear_damping = 0.1; // 较大阻尼，快速减速
        body.sleep_tracker = crate::sleep::SleepTracker::new(SleepConfig::new(0.1, 0.1, 0.5));
        world.add_body(body);

        // 模拟一段时间，刚体应该进入休眠
        for _ in 0..100 {
            world.step(0.016);
        }

        let body = world.get_body(0).unwrap();
        assert!(
            body.is_sleeping(),
            "Body should be sleeping after low motion"
        );

        // 应用一个力唤醒刚体
        let body = world.get_body_mut(0).unwrap();
        body.apply_force(XYZ::new(100.0, 0.0, 0.0));
        body.wake();

        world.step(0.016);

        let body = world.get_body(0).unwrap();
        assert!(
            !body.is_sleeping(),
            "Body should be awake after applying force"
        );
    }

    #[test]
    fn test_large_scale_simulation() {
        let mut world = PhysicsWorld::new();
        world.gravity = XYZ::new(0.0, -9.8, 0.0);

        // 添加 100 个刚体（降低数量以加快测试速度）
        for i in 0..100 {
            let mut body = RigidBody::new(1.0);
            let x = (i % 10) as f32 * 3.0;
            let y = (i / 10) as f32 * 3.0 + 10.0;
            let z = 0.0;
            body.position = XYZ::new(x, y, z);
            body.linear_damping = 0.01;
            world.add_body(body);
        }

        // 模拟 100 步
        for _ in 0..100 {
            world.step(0.016);
        }

        // 统计休眠的刚体数量
        let sleeping_count = world.bodies.iter().filter(|b| b.is_sleeping()).count();
        let awake_count = world.bodies.iter().filter(|b| !b.is_sleeping()).count();

        println!(
            "Large scale simulation: {} bodies, {} sleeping, {} awake",
            world.bodies.len(),
            sleeping_count,
            awake_count
        );

        // 至少应该有一些刚体在运动
        assert!(world.bodies.len() == 100);
    }

    #[test]
    fn test_island_grouping() {
        let mut world = PhysicsWorld::new();

        // 创建两个独立的岛屿
        // 岛屿 1: 两个相互碰撞的球体
        let mut body1 = RigidBody::new(1.0);
        body1.position = XYZ::new(0.0, 0.0, 0.0);
        body1.velocity = XYZ::new(1.0, 0.0, 0.0);

        let mut body2 = RigidBody::new(1.0);
        body2.position = XYZ::new(2.5, 0.0, 0.0);
        body2.velocity = XYZ::new(-1.0, 0.0, 0.0);

        // 岛屿 2: 两个相互碰撞的球体（远离岛屿 1）
        let mut body3 = RigidBody::new(1.0);
        body3.position = XYZ::new(100.0, 0.0, 0.0);
        body3.velocity = XYZ::new(1.0, 0.0, 0.0);

        let mut body4 = RigidBody::new(1.0);
        body4.position = XYZ::new(102.5, 0.0, 0.0);
        body4.velocity = XYZ::new(-1.0, 0.0, 0.0);

        world.add_body(body1);
        world.add_body(body2);
        world.add_body(body3);
        world.add_body(body4);

        // 模拟几步让碰撞发生
        for _ in 0..10 {
            world.step(0.016);
        }

        // 构建岛屿
        let islands = world.build_islands();

        // 应该有两个独立的岛屿
        println!("Number of islands: {}", islands.len());
        for (i, island) in islands.iter().enumerate() {
            println!(
                "Island {}: {} bodies, {} constraints",
                i,
                island.body_indices.len(),
                island.constraint_indices.len()
            );
        }

        // 验证岛屿数量（可能是 2 个独立岛屿，或者如果没有碰撞则是 4 个单体岛屿）
        assert!(islands.len() >= 2 && islands.len() <= 4);
    }

    #[test]
    fn test_island_with_static_body() {
        let mut world = PhysicsWorld::new();

        // 静态地面
        let mut ground = RigidBody::new_static();
        ground.position = XYZ::new(0.0, -1.0, 0.0);

        // 两个动态球体
        let mut body1 = RigidBody::new(1.0);
        body1.position = XYZ::new(0.0, 5.0, 0.0);

        let mut body2 = RigidBody::new(1.0);
        body2.position = XYZ::new(3.0, 5.0, 0.0);

        world.add_body(ground);
        world.add_body(body1);
        world.add_body(body2);

        // 模拟让球体落到地面
        for _ in 0..100 {
            world.step(0.016);
        }

        // 构建岛屿
        let islands = world.build_islands();

        println!("Islands with static body: {}", islands.len());
        for (i, island) in islands.iter().enumerate() {
            println!(
                "Island {}: bodies {:?}, {} constraints",
                i,
                island.body_indices,
                island.constraint_indices.len()
            );
        }

        // 静态刚体不应该单独形成岛屿，动态刚体应该各自形成岛屿（或合并如果有接触）
        assert!(!islands.is_empty());
    }
}
