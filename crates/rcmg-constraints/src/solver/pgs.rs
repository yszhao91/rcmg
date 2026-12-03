//! 旧刚体 PGS API 的兼容适配器。
//!
//! 本模块不再拥有求解算法。旧 `BodyState` 和分类型入口统一转换为
//! [`super::pgs_v2::PGSSolverV2`] 的约束与刚体状态，避免维护第二套顺序冲量实现。

use crate::{
    constraint::{Constraint, ConstraintType, SolverConfig},
    contact::ContactConstraint,
    inertia::{InertiaTensor, RigidBodyState},
    kinematic::JointConstraint,
};
use rcmg_core::{Quat, XYZ};

use super::pgs_v2::PGSSolverV2;

/// 旧版对角逆惯性刚体状态。
#[derive(Debug, Clone, Copy)]
pub struct BodyState {
    /// 线速度。
    pub linear_velocity: XYZ<f32>,
    /// 角速度。
    pub angular_velocity: XYZ<f32>,
    /// 逆质量，零表示静态刚体。
    pub inv_mass: f32,
    /// 对角逆惯性。
    pub inv_inertia: XYZ<f32>,
}

impl BodyState {
    /// 创建旧版刚体状态。
    pub fn new(
        linear_velocity: XYZ<f32>,
        angular_velocity: XYZ<f32>,
        inv_mass: f32,
        inv_inertia: XYZ<f32>,
    ) -> Self {
        Self {
            linear_velocity,
            angular_velocity,
            inv_mass,
            inv_inertia,
        }
    }

    /// 创建静态刚体。
    pub fn static_body() -> Self {
        Self::new(XYZ::ZERO, XYZ::ZERO, 0.0, XYZ::ZERO)
    }

    /// 应用线性冲量。
    pub fn apply_linear_impulse(&mut self, impulse: XYZ<f32>) {
        self.linear_velocity += impulse * self.inv_mass;
    }

    /// 应用角冲量。
    pub fn apply_angular_impulse(&mut self, impulse: XYZ<f32>) {
        self.angular_velocity += XYZ::new(
            impulse.x * self.inv_inertia.x,
            impulse.y * self.inv_inertia.y,
            impulse.z * self.inv_inertia.z,
        );
    }
}

/// 旧版 PGS 配置兼容器。
///
/// 新代码应直接使用 `SequentialImpulseSolver` 和统一 `Constraint`。
#[derive(Debug, Clone)]
pub struct PGSSolver {
    /// 最大迭代次数。
    pub max_iterations: usize,
    /// 松弛因子。
    pub relaxation: f32,
    /// 收敛容差。
    pub tolerance: f32,
}

impl Default for PGSSolver {
    fn default() -> Self {
        Self::new(10, 1.0, 1.0e-6)
    }
}

impl PGSSolver {
    /// 创建旧版配置兼容器。
    pub fn new(max_iterations: usize, relaxation: f32, tolerance: f32) -> Self {
        Self {
            max_iterations,
            relaxation,
            tolerance,
        }
    }

    /// 通过统一顺序冲量求解器求解接触约束。
    pub fn solve_contact(
        &self,
        constraints: &[ContactConstraint],
        bodies: &mut [BodyState],
    ) -> usize {
        let constraints = constraints
            .iter()
            .enumerate()
            .map(|(index, value)| {
                Constraint::new(
                    index as u64,
                    ConstraintType::Contact {
                        contact: value.contact,
                        restitution: value.restitution,
                        friction: value.friction,
                    },
                    vec![0, 1],
                )
            })
            .collect::<Vec<_>>();
        self.solve_unified(&constraints, bodies)
    }

    /// 通过统一顺序冲量求解器求解关节约束。
    pub fn solve_joint(&self, constraints: &[JointConstraint], bodies: &mut [BodyState]) -> usize {
        let constraints = constraints
            .iter()
            .enumerate()
            .map(|(index, value)| {
                Constraint::new(
                    index as u64,
                    ConstraintType::Joint {
                        joint_type: value.joint_type.clone(),
                        anchor_a: value.anchor_a,
                        anchor_b: value.anchor_b,
                        ref_orientation_a: value.ref_orientation_a,
                        ref_orientation_b: value.ref_orientation_b,
                    },
                    vec![0, 1],
                )
            })
            .collect::<Vec<_>>();
        self.solve_unified(&constraints, bodies)
    }

    fn solve_unified(&self, constraints: &[Constraint], bodies: &mut [BodyState]) -> usize {
        if bodies.len() < 2 || constraints.is_empty() {
            return 0;
        }
        let mut unified = bodies
            .iter()
            .map(|body| {
                RigidBodyState::new(
                    XYZ::ZERO,
                    Quat::IDENTITY,
                    body.linear_velocity,
                    body.angular_velocity,
                    body.inv_mass,
                    InertiaTensor::from_diagonal(
                        body.inv_inertia.x,
                        body.inv_inertia.y,
                        body.inv_inertia.z,
                    ),
                )
            })
            .collect::<Vec<_>>();
        let mut solver = PGSSolverV2::new(SolverConfig {
            max_iterations: self.max_iterations,
            relaxation: self.relaxation,
            tolerance: self.tolerance,
            use_priority_layers: false,
            use_preprocessing: true,
            use_simd: false,
        });
        let iterations = solver.solve(constraints, &mut unified);
        for (legacy, solved) in bodies.iter_mut().zip(unified) {
            legacy.linear_velocity = solved.linear_velocity;
            legacy.angular_velocity = solved.angular_velocity;
        }
        iterations
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contact::ContactPoint;

    #[test]
    fn legacy_contact_delegates_to_unified_solver() {
        let solver = PGSSolver::default();
        let constraint = ContactConstraint::new(
            ContactPoint::new(XYZ::ZERO, XYZ::new(0.0, 1.0, 0.0), 0.1),
            0.0,
            0.0,
            XYZ::new(0.0, -1.0, 0.0),
        );
        let mut bodies = vec![
            BodyState::new(
                XYZ::new(0.0, -1.0, 0.0),
                XYZ::ZERO,
                1.0,
                XYZ::new(1.0, 1.0, 1.0),
            ),
            BodyState::static_body(),
        ];
        assert!(solver.solve_contact(&[constraint], &mut bodies) > 0);
        assert!(bodies[0].linear_velocity.y >= -1.0);
    }
}
