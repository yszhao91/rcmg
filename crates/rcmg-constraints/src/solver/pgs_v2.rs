//! 新版 PGS 求解器
//!
//! 支持多体约束、完整惯性张量、优先级系统

#![allow(clippy::assign_op_pattern)]

use crate::constraint::{Constraint, ConstraintType, SolverConfig};
use crate::inertia::RigidBodyState;
use crate::solver::jacobian::ConstraintJacobian;
use crate::solver::priority::{LayeredSolveStrategy, PriorityManager};
use rcmg_core::XYZ;

/// 约束求解上下文
#[derive(Debug, Clone)]
struct ConstraintContext {
    /// 约束索引
    constraint_idx: usize,

    /// Jacobian 矩阵
    jacobian: ConstraintJacobian,

    /// 有效质量
    effective_mass: f32,

    /// 累积冲量（用于热启动）
    accumulated_impulse: f32,

    /// 速度偏置（用于恢复系数）
    velocity_bias: f32,
}

/// 新版 PGS 求解器
#[derive(Debug, Clone)]
pub struct PGSSolverV2 {
    /// 求解器配置
    config: SolverConfig,

    /// 约束上下文缓存
    contexts: Vec<ConstraintContext>,

    /// 优先级管理器
    priority_manager: Option<PriorityManager>,
}

impl Default for PGSSolverV2 {
    fn default() -> Self {
        Self::with_default_config()
    }
}

impl PGSSolverV2 {
    /// 创建新的求解器
    pub fn new(config: SolverConfig) -> Self {
        Self {
            config,
            contexts: Vec::new(),
            priority_manager: None,
        }
    }

    /// 使用默认配置创建求解器
    pub fn with_default_config() -> Self {
        Self::new(SolverConfig::default())
    }

    /// 预处理约束
    ///
    /// 构建 Jacobian 矩阵和有效质量
    fn preprocess(&mut self, constraints: &[Constraint], bodies: &[RigidBodyState]) {
        self.contexts.clear();
        self.contexts.reserve(constraints.len());

        for (idx, constraint) in constraints.iter().enumerate() {
            if !constraint.enabled {
                continue;
            }

            // 仅处理 2 体约束（多体约束需要更复杂的处理）
            if constraint.body_indices.len() != 2 {
                continue;
            }

            let body_a_idx = constraint.body_indices[0];
            let body_b_idx = constraint.body_indices[1];

            if body_a_idx >= bodies.len() || body_b_idx >= bodies.len() {
                continue;
            }

            let body_a = &bodies[body_a_idx];
            let body_b = &bodies[body_b_idx];

            // 根据约束类型构建 Jacobian
            let jacobian = self.build_jacobian(constraint, body_a, body_b);

            // 计算有效质量
            let effective_mass = jacobian.compute_effective_mass(
                body_a.inv_mass,
                &body_a.inv_inertia_world,
                body_b.inv_mass,
                &body_b.inv_inertia_world,
            );

            // 计算初始相对速度（用于恢复系数）
            let rel_vel = jacobian.linear_a.dot(body_a.linear_velocity)
                + jacobian.angular_a.dot(body_a.angular_velocity)
                + jacobian.linear_b.dot(body_b.linear_velocity)
                + jacobian.angular_b.dot(body_b.angular_velocity);

            // 计算速度偏置（恢复系数）
            let velocity_bias = match &constraint.constraint_type {
                // 只有当物体正在接近时才应用恢复系数
                ConstraintType::Contact { restitution, .. } if rel_vel < -0.01 => {
                    -restitution * rel_vel
                }
                _ => 0.0,
            };

            self.contexts.push(ConstraintContext {
                constraint_idx: idx,
                jacobian,
                effective_mass,
                accumulated_impulse: 0.0,
                velocity_bias,
            });
        }
    }

    /// 构建约束的 Jacobian 矩阵
    fn build_jacobian(
        &self,
        constraint: &Constraint,
        body_a: &RigidBodyState,
        body_b: &RigidBodyState,
    ) -> ConstraintJacobian {
        match &constraint.constraint_type {
            ConstraintType::Contact { contact, .. } => {
                // 接触约束：点对点约束沿法向
                let r_a = contact.position - body_a.position;
                let r_b = contact.position - body_b.position;
                ConstraintJacobian::point_to_point(r_a, r_b, contact.normal)
            }

            ConstraintType::Joint {
                anchor_a, anchor_b, ..
            } => {
                // 关节约束：点对点约束
                let world_anchor_a = body_a.position + body_a.rotation * *anchor_a;
                let world_anchor_b = body_b.position + body_b.rotation * *anchor_b;
                let r_a = world_anchor_a - body_a.position;
                let r_b = world_anchor_b - body_b.position;
                let direction = (world_anchor_b - world_anchor_a).normalize();
                ConstraintJacobian::point_to_point(r_a, r_b, direction)
            }

            ConstraintType::Geometric { constraint } => {
                use crate::geometric::GeometricConstraint;
                match constraint {
                    GeometricConstraint::PointOnPlane {
                        point,
                        plane_origin,
                        plane_normal,
                    } => {
                        let r_a = *plane_origin - body_a.position;
                        let r_b = *point - body_b.position;
                        let normal = plane_normal.normalize();
                        ConstraintJacobian::point_on_plane(r_a, r_b, normal)
                    }

                    GeometricConstraint::PointOnLine {
                        point,
                        line_origin,
                        line_direction,
                    } => {
                        let r_a = *line_origin - body_a.position;
                        let r_b = *point - body_b.position;
                        let dir = line_direction.normalize();
                        let perp_dir = if dir.x.abs() < 0.9 {
                            XYZ::new(1.0, 0.0, 0.0).cross(dir).normalize()
                        } else {
                            XYZ::new(0.0, 1.0, 0.0).cross(dir).normalize()
                        };
                        ConstraintJacobian::point_on_line(r_a, r_b, dir, perp_dir)
                    }

                    GeometricConstraint::Distance {
                        point1,
                        point2,
                        distance: _distance,
                    } => {
                        let r_a = *point1 - body_a.position;
                        let r_b = *point2 - body_b.position;
                        let direction = (*point2 - *point1).normalize();
                        ConstraintJacobian::distance(r_a, r_b, direction)
                    }

                    GeometricConstraint::Parallel { vector1, vector2 } => {
                        let v1 = vector1.normalize();
                        let v2 = vector2.normalize();
                        let cross = v1.cross(v2);
                        let perp_dir = if cross.length_squared() < 1e-12 {
                            XYZ::new(0.0, 0.0, 1.0).cross(v1).normalize()
                        } else {
                            cross.normalize()
                        };
                        ConstraintJacobian::parallel(v1, v2, perp_dir)
                    }

                    GeometricConstraint::Perpendicular { vector1, vector2 } => {
                        let v1 = vector1.normalize();
                        let v2 = vector2.normalize();
                        ConstraintJacobian::perpendicular(v1, v2)
                    }

                    GeometricConstraint::Angle {
                        vector1,
                        vector2,
                        angle,
                    } => {
                        let v1 = vector1.normalize();
                        let v2 = vector2.normalize();
                        ConstraintJacobian::angle(v1, v2, *angle)
                    }

                    GeometricConstraint::Tangent {
                        point1,
                        point2,
                        normal,
                        radius1: _radius1,
                        radius2: _radius2,
                    } => {
                        let r_a = *point1 - body_a.position;
                        let r_b = *point2 - body_b.position;
                        let n = normal.normalize();
                        ConstraintJacobian::tangent(r_a, r_b, n)
                    }

                    GeometricConstraint::Concentric {
                        center1,
                        center2,
                        axis_direction,
                    } => {
                        let r_a = *center1 - body_a.position;
                        let r_b = *center2 - body_b.position;
                        let axis = axis_direction.normalize();
                        let perp_dir = if axis.x.abs() < 0.9 {
                            XYZ::new(1.0, 0.0, 0.0).cross(axis).normalize()
                        } else {
                            XYZ::new(0.0, 1.0, 0.0).cross(axis).normalize()
                        };
                        ConstraintJacobian::concentric(r_a, r_b, axis, perp_dir)
                    }

                    GeometricConstraint::Coincident {
                        point1,
                        point2,
                        normal,
                    } => {
                        let r_a = *point1 - body_a.position;
                        let r_b = *point2 - body_b.position;
                        if let Some(n) = normal {
                            let n = n.normalize();
                            ConstraintJacobian::point_on_plane(r_a, r_b, n)
                        } else {
                            let direction = (*point2 - *point1).normalize();
                            ConstraintJacobian::distance(r_a, r_b, direction)
                        }
                    }

                    GeometricConstraint::Symmetric {
                        point1,
                        point2,
                        plane_origin: _plane_origin,
                        plane_normal,
                    } => {
                        let midpoint = (*point1 + *point2) * 0.5;
                        let r_a = midpoint - body_a.position;
                        let r_b = midpoint - body_b.position;
                        let normal = plane_normal.normalize();
                        ConstraintJacobian::point_on_plane(r_a, r_b, normal)
                    }

                    GeometricConstraint::Lock => ConstraintJacobian::zero(),
                }
            }

            ConstraintType::Custom { .. } => ConstraintJacobian::zero(),
        }
    }

    /// 求解约束
    ///
    /// # Arguments
    ///
    /// * `constraints` - 约束列表
    /// * `bodies` - 刚体状态列表（可变）
    ///
    /// # Returns
    ///
    /// 实际迭代次数
    pub fn solve(&mut self, constraints: &[Constraint], bodies: &mut [RigidBodyState]) -> usize {
        if constraints.is_empty() {
            return 0;
        }

        // 预处理
        if self.config.use_preprocessing {
            self.preprocess(constraints, bodies);
        }

        // 构建优先级管理器
        if self.config.use_priority_layers {
            self.priority_manager = Some(PriorityManager::from_constraints(constraints));
        }

        // 根据是否启用优先级选择求解策略
        if self.config.use_priority_layers && self.priority_manager.as_ref().unwrap().is_layered() {
            self.solve_layered(constraints, bodies)
        } else {
            self.solve_flat(constraints, bodies)
        }
    }

    /// 平面求解（无优先级）
    fn solve_flat(&mut self, constraints: &[Constraint], bodies: &mut [RigidBodyState]) -> usize {
        let mut iterations = 0;

        for _ in 0..self.config.max_iterations {
            iterations += 1;
            let mut max_impulse = 0.0_f32;

            for i in 0..self.contexts.len() {
                let constraint = &constraints[self.contexts[i].constraint_idx];
                let body_a_idx = constraint.body_indices[0];
                let body_b_idx = constraint.body_indices[1];

                // 提取需要的数据（避免借用冲突）
                let jacobian = self.contexts[i].jacobian;
                let effective_mass = self.contexts[i].effective_mass;

                // 计算约束违反
                let violation = self.compute_violation(
                    &self.contexts[i],
                    constraint,
                    &bodies[body_a_idx],
                    &bodies[body_b_idx],
                    &jacobian,
                );

                // 计算冲量
                let (impulse, new_acc) = self.compute_impulse(
                    constraint,
                    violation,
                    effective_mass,
                    self.contexts[i].accumulated_impulse,
                );

                self.contexts[i].accumulated_impulse = new_acc;

                // 应用冲量（使用 split_at_mut 避免借用冲突）
                if body_a_idx != body_b_idx {
                    let (body_a, body_b) = if body_a_idx < body_b_idx {
                        let (left, right) = bodies.split_at_mut(body_b_idx);
                        (&mut left[body_a_idx], &mut right[0])
                    } else {
                        let (left, right) = bodies.split_at_mut(body_a_idx);
                        (&mut right[0], &mut left[body_b_idx])
                    };

                    let (dv_a, domega_a, dv_b, domega_b) = jacobian.apply_impulse(
                        impulse,
                        body_a.inv_mass,
                        &body_a.inv_inertia_world,
                        body_b.inv_mass,
                        &body_b.inv_inertia_world,
                    );

                    body_a.linear_velocity = body_a.linear_velocity + dv_a;
                    body_a.angular_velocity = body_a.angular_velocity + domega_a;
                    body_b.linear_velocity = body_b.linear_velocity + dv_b;
                    body_b.angular_velocity = body_b.angular_velocity + domega_b;
                }

                max_impulse = max_impulse.max(impulse.abs());
            }

            // 检查收敛
            if max_impulse < self.config.tolerance {
                break;
            }
        }

        iterations
    }

    /// 分层求解（按优先级）
    fn solve_layered(
        &mut self,
        constraints: &[Constraint],
        bodies: &mut [RigidBodyState],
    ) -> usize {
        let priority_manager = self.priority_manager.as_ref().unwrap();

        // 克隆层数据以避免借用冲突
        let layers: Vec<_> = priority_manager
            .layers()
            .iter()
            .map(|layer| layer.constraint_indices.clone())
            .collect();

        let mut total_iterations = 0;

        match self.config.use_priority_layers {
            true if matches!(
                priority_manager
                    .layers()
                    .first()
                    .map(|_| LayeredSolveStrategy::Sequential),
                Some(LayeredSolveStrategy::Sequential)
            ) =>
            {
                // Sequential：每层完全收敛
                for layer_indices in &layers {
                    total_iterations += self.solve_layer(
                        constraints,
                        bodies,
                        layer_indices,
                        self.config.max_iterations,
                    );
                }
            }

            _ => {
                // Iterative/Weighted：交替迭代
                for _ in 0..self.config.max_iterations {
                    let mut converged = true;

                    for layer_indices in &layers {
                        let iters = self.solve_layer(
                            constraints,
                            bodies,
                            layer_indices,
                            1, // 每层迭代一次
                        );
                        total_iterations += iters;

                        if iters > 0 {
                            converged = false;
                        }
                    }

                    if converged {
                        break;
                    }
                }
            }
        }

        total_iterations
    }

    /// 求解单个优先级层
    fn solve_layer(
        &mut self,
        constraints: &[Constraint],
        bodies: &mut [RigidBodyState],
        constraint_indices: &[usize],
        max_iterations: usize,
    ) -> usize {
        let mut iterations = 0;

        for _ in 0..max_iterations {
            iterations += 1;
            let mut max_impulse = 0.0_f32;

            for &constraint_idx in constraint_indices {
                // 找到对应的上下文
                let context_idx = self
                    .contexts
                    .iter()
                    .position(|ctx| ctx.constraint_idx == constraint_idx);

                if let Some(ctx_idx) = context_idx {
                    let constraint = &constraints[constraint_idx];
                    let body_a_idx = constraint.body_indices[0];
                    let body_b_idx = constraint.body_indices[1];

                    // 提取需要的数据
                    let jacobian = self.contexts[ctx_idx].jacobian;
                    let effective_mass = self.contexts[ctx_idx].effective_mass;

                    // 计算约束违反
                    let violation = self.compute_violation(
                        &self.contexts[ctx_idx],
                        constraint,
                        &bodies[body_a_idx],
                        &bodies[body_b_idx],
                        &jacobian,
                    );

                    // 计算冲量
                    let (impulse, new_acc) = self.compute_impulse(
                        constraint,
                        violation,
                        effective_mass,
                        self.contexts[ctx_idx].accumulated_impulse,
                    );
                    self.contexts[ctx_idx].accumulated_impulse = new_acc;

                    // 应用冲量
                    if body_a_idx != body_b_idx {
                        let (body_a, body_b) = if body_a_idx < body_b_idx {
                            let (left, right) = bodies.split_at_mut(body_b_idx);
                            (&mut left[body_a_idx], &mut right[0])
                        } else {
                            let (left, right) = bodies.split_at_mut(body_a_idx);
                            (&mut right[0], &mut left[body_b_idx])
                        };

                        let (dv_a, domega_a, dv_b, domega_b) = jacobian.apply_impulse(
                            impulse,
                            body_a.inv_mass,
                            &body_a.inv_inertia_world,
                            body_b.inv_mass,
                            &body_b.inv_inertia_world,
                        );

                        body_a.linear_velocity = body_a.linear_velocity + dv_a;
                        body_a.angular_velocity = body_a.angular_velocity + domega_a;
                        body_b.linear_velocity = body_b.linear_velocity + dv_b;
                        body_b.angular_velocity = body_b.angular_velocity + domega_b;
                    }

                    max_impulse = max_impulse.max(impulse.abs());
                }
            }

            // 检查收敛
            if max_impulse < self.config.tolerance {
                break;
            }
        }

        iterations
    }

    /// 计算约束违反
    fn compute_violation(
        &self,
        context: &ConstraintContext,
        constraint: &Constraint,
        body_a: &RigidBodyState,
        body_b: &RigidBodyState,
        jacobian: &ConstraintJacobian,
    ) -> f32 {
        // 计算相对速度：J * v
        let rel_vel = jacobian.linear_a.dot(body_a.linear_velocity)
            + jacobian.angular_a.dot(body_a.angular_velocity)
            + jacobian.linear_b.dot(body_b.linear_velocity)
            + jacobian.angular_b.dot(body_b.angular_velocity);

        match &constraint.constraint_type {
            ConstraintType::Contact { contact, .. } => {
                // 位置修正项（Baumgarte 稳定）
                // 使用更小的系数减少能量注入，并添加 slop 阈值
                const BAUMGARTE_COEFF: f32 = 0.1; // 从 0.2 降低到 0.1
                const SLOP: f32 = 0.01; // 允许的穿透容差

                let position_bias = if contact.penetration > SLOP {
                    (contact.penetration - SLOP) * BAUMGARTE_COEFF
                } else {
                    0.0
                };

                // 使用预计算的 velocity_bias（恢复系数只在初始化时计算一次）
                -rel_vel + context.velocity_bias + position_bias
            }
            _ => {
                // 其他约束类型：简单的速度约束
                -rel_vel
            }
        }
    }

    /// 计算冲量大小
    fn compute_impulse(
        &self,
        constraint: &Constraint,
        violation: f32,
        effective_mass: f32,
        accumulated_impulse: f32,
    ) -> (f32, f32) {
        if effective_mass <= 0.0 {
            return (0.0, accumulated_impulse);
        }

        // 计算未限制的冲量
        let mut impulse = violation / effective_mass * self.config.relaxation;

        // 软约束处理
        if constraint.is_soft {
            impulse *= constraint.stiffness;
        }

        let new_accumulated = if constraint.max_force > 0.0 {
            // 应用力上限
            (accumulated_impulse + impulse).clamp(-constraint.max_force, constraint.max_force)
        } else if matches!(constraint.constraint_type, ConstraintType::Contact { .. }) {
            // 接触约束：仅允许推力（非负）
            (accumulated_impulse + impulse).max(0.0)
        } else {
            accumulated_impulse + impulse
        };

        let delta_impulse = new_accumulated - accumulated_impulse;
        (delta_impulse, new_accumulated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constraint::ConstraintType;
    use crate::contact::ContactPoint;
    use crate::inertia::InertiaTensor;
    use rcmg_core::Quat;

    fn create_test_body(vel: XYZ<f32>) -> RigidBodyState {
        RigidBodyState::new(
            XYZ::ZERO,
            Quat::IDENTITY,
            vel,
            XYZ::ZERO,
            1.0,
            InertiaTensor::from_diagonal(1.0, 1.0, 1.0),
        )
    }

    #[test]
    fn test_solver_creation() {
        let solver = PGSSolverV2::default();
        assert_eq!(solver.config.max_iterations, 10);
    }

    #[test]
    fn test_empty_constraints() {
        let mut solver = PGSSolverV2::default();
        let mut bodies = vec![create_test_body(XYZ::ZERO)];
        let iterations = solver.solve(&[], &mut bodies);
        assert_eq!(iterations, 0);
    }

    #[test]
    fn test_contact_constraint_solve() {
        let mut solver = PGSSolverV2::new(SolverConfig {
            use_preprocessing: true,
            ..Default::default()
        });

        let contact = ContactPoint::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            -0.1, // 穿透
        );

        let constraint = Constraint::new(
            1,
            ConstraintType::Contact {
                contact,
                restitution: 0.0,
                friction: 0.0,
            },
            vec![0, 1],
        );

        let mut bodies = vec![
            create_test_body(XYZ::new(0.0, -1.0, 0.0)), // 向下运动
            create_test_body(XYZ::ZERO),                // 静止
        ];

        let initial_vel = bodies[0].linear_velocity.y;
        let iterations = solver.solve(&[constraint], &mut bodies);

        assert!(iterations > 0);
        // 应该减少向下的速度（或至少不变）
        assert!(bodies[0].linear_velocity.y >= initial_vel);
    }

    #[test]
    fn test_priority_solve() {
        let mut solver = PGSSolverV2::new(SolverConfig {
            use_priority_layers: true,
            ..Default::default()
        });

        let contact = ContactPoint::new(XYZ::ZERO, XYZ::new(0.0, 1.0, 0.0), -0.1);

        let constraints = vec![
            Constraint::new(
                1,
                ConstraintType::Contact {
                    contact,
                    restitution: 0.0,
                    friction: 0.0,
                },
                vec![0, 1],
            )
            .with_priority(200),
            Constraint::new(
                2,
                ConstraintType::Contact {
                    contact,
                    restitution: 0.0,
                    friction: 0.0,
                },
                vec![1, 2],
            )
            .with_priority(100),
        ];

        let mut bodies = vec![
            create_test_body(XYZ::new(0.0, -1.0, 0.0)),
            create_test_body(XYZ::ZERO),
            create_test_body(XYZ::ZERO),
        ];

        let iterations = solver.solve(&constraints, &mut bodies);
        assert!(iterations > 0);
    }

    #[test]
    fn test_no_bodies() {
        let mut solver = PGSSolverV2::new(SolverConfig::default());

        let contact = ContactPoint::new(XYZ::ZERO, XYZ::new(0.0, 1.0, 0.0), -0.1);

        let constraint = Constraint::new(
            1,
            ConstraintType::Contact {
                contact,
                restitution: 0.0,
                friction: 0.0,
            },
            vec![0, 1],
        );

        let mut bodies = vec![];
        let _iterations = solver.solve(&[constraint], &mut bodies);
        // 无刚体输入必须安全返回，且不能凭空创建刚体。
        assert!(bodies.is_empty());
    }

    #[test]
    fn test_single_body_constraint() {
        let mut solver = PGSSolverV2::new(SolverConfig::default());

        let contact = ContactPoint::new(XYZ::ZERO, XYZ::new(0.0, 1.0, 0.0), -0.1);

        let constraint = Constraint::new(
            1,
            ConstraintType::Contact {
                contact,
                restitution: 0.0,
                friction: 0.0,
            },
            vec![0], // 单个刚体约束
        );

        let mut bodies = vec![create_test_body(XYZ::new(0.0, -1.0, 0.0))];

        let iterations = solver.solve(&[constraint], &mut bodies);
        assert!(iterations > 0);
    }

    #[test]
    fn test_high_restitution() {
        let mut solver = PGSSolverV2::new(SolverConfig::default());

        let contact = ContactPoint::new(XYZ::ZERO, XYZ::new(0.0, 1.0, 0.0), -0.1);

        let constraint = Constraint::new(
            1,
            ConstraintType::Contact {
                contact,
                restitution: 1.0, // 完全弹性碰撞
                friction: 0.0,
            },
            vec![0, 1],
        );

        let mut bodies = vec![
            create_test_body(XYZ::new(0.0, -1.0, 0.0)),
            create_test_body(XYZ::ZERO),
        ];

        let initial_vel = bodies[0].linear_velocity.y;
        let iterations = solver.solve(&[constraint], &mut bodies);

        assert!(iterations > 0);
        // 高弹性应该减少穿透速度或反弹
        assert!(bodies[0].linear_velocity.y >= initial_vel);
    }

    #[test]
    fn test_zero_mass_body() {
        let mut solver = PGSSolverV2::new(SolverConfig::default());

        let contact = ContactPoint::new(XYZ::ZERO, XYZ::new(0.0, 1.0, 0.0), -0.1);

        let constraint = Constraint::new(
            1,
            ConstraintType::Contact {
                contact,
                restitution: 0.0,
                friction: 0.0,
            },
            vec![0, 1],
        );

        let mut body_zero_mass = create_test_body(XYZ::new(0.0, -1.0, 0.0));
        body_zero_mass.inv_mass = 0.0; // 无限质量（静态物体）

        let mut bodies = vec![body_zero_mass, create_test_body(XYZ::ZERO)];

        let iterations = solver.solve(&[constraint], &mut bodies);
        assert!(iterations > 0);
        // 无限质量的物体速度不应改变
        assert_eq!(bodies[0].linear_velocity.y, -1.0);
    }
}
