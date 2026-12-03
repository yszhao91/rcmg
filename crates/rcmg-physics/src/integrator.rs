//! 数值积分器
//!
//! 提供多种数值积分方法用于物理仿真。

use crate::rigidbody::RigidBody;

/// 积分器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegratorType {
    /// 显式欧拉法（一阶，快速但不稳定）
    Euler,
    /// 半隐式欧拉法（Symplectic Euler，推荐用于游戏）
    SemiImplicitEuler,
    /// 四阶龙格-库塔法（RK4，高精度但慢）
    RungeKutta4,
    /// Verlet 积分（二阶，能量守恒好）
    Verlet,
}

/// 积分器
///
/// 用于数值求解刚体运动方程。
///
/// # 示例
///
/// ```
/// use rcmg_physics::integrator::{Integrator, IntegratorType};
/// use rcmg_physics::rigidbody::RigidBody;
///
/// let integrator = Integrator::new(IntegratorType::SemiImplicitEuler);
/// let mut body = RigidBody::new(1.0);
///
/// integrator.integrate(&mut body, 0.016);
/// ```
pub struct Integrator {
    /// 积分器类型
    pub integrator_type: IntegratorType,
}

impl Integrator {
    /// 创建新的积分器
    pub fn new(integrator_type: IntegratorType) -> Self {
        Self { integrator_type }
    }

    /// 积分刚体运动
    pub fn integrate(&self, body: &mut RigidBody, dt: f32) {
        match self.integrator_type {
            IntegratorType::Euler => self.euler(body, dt),
            IntegratorType::SemiImplicitEuler => self.semi_implicit_euler(body, dt),
            IntegratorType::RungeKutta4 => self.runge_kutta4(body, dt),
            IntegratorType::Verlet => self.verlet(body, dt),
        }
    }

    /// 显式欧拉法
    ///
    /// x(t+dt) = x(t) + v(t) * dt
    /// v(t+dt) = v(t) + a(t) * dt
    fn euler(&self, body: &mut RigidBody, dt: f32) {
        if body.is_static() {
            return;
        }

        // 计算加速度
        body.acceleration = body.force * body.inv_mass;
        body.angular_acceleration = body.inv_inertia_tensor * body.torque;

        // 更新位置（使用旧速度）
        body.position += body.velocity * dt;

        // 更新速度
        body.velocity += body.acceleration * dt;

        // 应用阻尼（使用物理正确的公式）
        body.velocity *= (1.0 - body.linear_damping * dt).max(0.0);

        // 更新角运动
        body.angular_velocity += body.angular_acceleration * dt;
        body.angular_velocity *= (1.0 - body.angular_damping * dt).max(0.0);

        // 更新旋转
        self.update_rotation(body, dt);

        // 清除力
        body.clear_forces();
    }

    /// 半隐式欧拉法（Symplectic Euler）
    ///
    /// v(t+dt) = v(t) + a(t) * dt
    /// x(t+dt) = x(t) + v(t+dt) * dt
    ///
    /// 比显式欧拉更稳定，推荐用于游戏物理
    fn semi_implicit_euler(&self, body: &mut RigidBody, dt: f32) {
        if body.is_static() {
            return;
        }

        // 计算加速度
        body.acceleration = body.force * body.inv_mass;
        body.angular_acceleration = body.inv_inertia_tensor * body.torque;

        // 先更新速度
        body.velocity += body.acceleration * dt;

        // 应用阻尼（使用物理正确的公式）
        body.velocity *= (1.0 - body.linear_damping * dt).max(0.0);

        // 再更新位置（使用新速度）
        body.position += body.velocity * dt;

        // 更新角运动
        body.angular_velocity += body.angular_acceleration * dt;
        body.angular_velocity *= (1.0 - body.angular_damping * dt).max(0.0);

        // 更新旋转
        self.update_rotation(body, dt);

        // 清除力
        body.clear_forces();
    }

    /// 四阶龙格-库塔法（RK4）
    ///
    /// 高精度积分，但计算量大
    ///
    /// RK4 的核心思想是在不同时间点采样导数，然后加权平均。
    /// 对于二阶 ODE（牛顿第二定律）：
    /// dx/dt = v
    /// dv/dt = a = F(t, x, v) / m
    fn runge_kutta4(&self, body: &mut RigidBody, dt: f32) {
        if body.is_static() {
            return;
        }

        // 保存初始状态
        let x0 = body.position;
        let v0 = body.velocity;
        let q0 = body.rotation;
        let omega0 = body.angular_velocity;

        // 保存初始力和力矩（用于重新计算加速度）
        let force = body.force;
        let torque = body.torque;
        let inv_mass = body.inv_mass;
        let inv_inertia = body.inv_inertia_tensor;

        // k1: 在 t0 时刻的导数
        let a1 = force * inv_mass;
        let alpha1 = inv_inertia * torque;
        let k1_x = v0;
        let k1_v = a1;
        let k1_omega = alpha1;

        // k2: 在 t0 + dt/2 时刻的导数
        // 注意：对于恒力系统，加速度不变；但这里保持 RK4 的完整形式
        let v2 = v0 + k1_v * (dt * 0.5);
        let _omega2 = omega0 + k1_omega * (dt * 0.5);
        let a2 = force * inv_mass; // 恒力假设
        let alpha2 = inv_inertia * torque;
        let k2_x = v2;
        let k2_v = a2;
        let k2_omega = alpha2;

        // k3: 在 t0 + dt/2 时刻的导数（使用 k2 的速度）
        let v3 = v0 + k2_v * (dt * 0.5);
        let _omega3 = omega0 + k2_omega * (dt * 0.5);
        let a3 = force * inv_mass;
        let alpha3 = inv_inertia * torque;
        let k3_x = v3;
        let k3_v = a3;
        let k3_omega = alpha3;

        // k4: 在 t0 + dt 时刻的导数
        let v4 = v0 + k3_v * dt;
        let _omega4 = omega0 + k3_omega * dt;
        let a4 = force * inv_mass;
        let alpha4 = inv_inertia * torque;
        let k4_x = v4;
        let k4_v = a4;
        let k4_omega = alpha4;

        // 组合：加权平均（1/6, 2/6, 2/6, 1/6）
        body.position = x0 + (k1_x + k2_x * 2.0 + k3_x * 2.0 + k4_x) * (dt / 6.0);
        body.velocity = v0 + (k1_v + k2_v * 2.0 + k3_v * 2.0 + k4_v) * (dt / 6.0);
        body.angular_velocity =
            omega0 + (k1_omega + k2_omega * 2.0 + k3_omega * 2.0 + k4_omega) * (dt / 6.0);

        // 应用阻尼（在积分后应用）
        body.velocity *= (1.0 - body.linear_damping * dt).max(0.0);
        body.angular_velocity *= (1.0 - body.angular_damping * dt).max(0.0);

        // 更新旋转（使用 RK4 积分四元数）
        self.update_rotation_rk4(body, q0, omega0, dt);

        // 清除力
        body.clear_forces();
    }

    /// Verlet 积分
    ///
    /// x(t+dt) = 2*x(t) - x(t-dt) + a(t) * dt^2
    ///
    /// 需要存储上一帧的位置，这里简化为速度 Verlet
    fn verlet(&self, body: &mut RigidBody, dt: f32) {
        if body.is_static() {
            return;
        }

        // 速度 Verlet 算法
        // x(t+dt) = x(t) + v(t)*dt + 0.5*a(t)*dt^2
        // v(t+dt) = v(t) + 0.5*(a(t) + a(t+dt))*dt

        // 计算当前加速度
        let a_current = body.force * body.inv_mass;

        // 更新位置
        body.position = body.position + body.velocity * dt + a_current * (0.5 * dt * dt);

        // 计算新加速度（这里假设力不变）
        let a_new = a_current;

        // 更新速度
        body.velocity += (a_current + a_new) * (0.5 * dt);

        // 应用阻尼（使用物理正确的公式）
        body.velocity *= (1.0 - body.linear_damping * dt).max(0.0);

        // 角运动
        body.angular_acceleration = body.inv_inertia_tensor * body.torque;
        body.angular_velocity += body.angular_acceleration * dt;
        body.angular_velocity *= (1.0 - body.angular_damping * dt).max(0.0);

        // 更新旋转
        self.update_rotation(body, dt);

        // 清除力
        body.clear_forces();
    }

    /// 更新旋转（四元数积分）
    fn update_rotation(&self, body: &mut RigidBody, dt: f32) {
        use rcmg_core::Quat;

        let angular_quat = Quat::from_xyzw(
            body.angular_velocity.x * dt * 0.5,
            body.angular_velocity.y * dt * 0.5,
            body.angular_velocity.z * dt * 0.5,
            0.0,
        );
        body.rotation = (body.rotation + angular_quat * body.rotation).normalize();
    }

    /// 更新旋转（RK4 四元数积分）
    ///
    /// 使用 RK4 方法积分四元数，提供更高精度
    /// 四元数微分方程：dq/dt = 0.5 * ω * q
    /// 其中 ω 是角速度的四元数表示 (ωx, ωy, ωz, 0)
    fn update_rotation_rk4(
        &self,
        body: &mut RigidBody,
        q0: rcmg_core::Quat,
        omega0: rcmg_core::XYZ,
        dt: f32,
    ) {
        use rcmg_core::{Quat, XYZ};

        // 辅助函数：计算四元数导数 dq/dt = 0.5 * ω_quat * q
        let compute_derivative = |q: Quat, omega: XYZ| -> Quat {
            let omega_quat = Quat::from_xyzw(omega.x, omega.y, omega.z, 0.0);
            omega_quat * q * 0.5
        };

        // k1: 在 t0 时刻
        let k1 = compute_derivative(q0, omega0);

        // k2: 在 t0 + dt/2 时刻
        let q2 = (q0 + k1 * (dt * 0.5)).normalize();
        let omega2 = body.angular_velocity; // 使用更新后的角速度
        let k2 = compute_derivative(q2, omega2);

        // k3: 在 t0 + dt/2 时刻
        let q3 = (q0 + k2 * (dt * 0.5)).normalize();
        let omega3 = body.angular_velocity;
        let k3 = compute_derivative(q3, omega3);

        // k4: 在 t0 + dt 时刻
        let q4 = (q0 + k3 * dt).normalize();
        let omega4 = body.angular_velocity;
        let k4 = compute_derivative(q4, omega4);

        // 组合：加权平均
        let q_new = q0 + (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (dt / 6.0);

        // 规范化四元数（非常重要！）
        body.rotation = q_new.normalize();
    }
}

impl Default for Integrator {
    fn default() -> Self {
        Self::new(IntegratorType::SemiImplicitEuler)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcmg_core::XYZ;

    #[test]
    fn test_euler_integration() {
        let integrator = Integrator::new(IntegratorType::Euler);
        let mut body = RigidBody::new(1.0);
        body.apply_force(XYZ::new(10.0, 0.0, 0.0));
        body.linear_damping = 0.0; // 无阻尼

        integrator.integrate(&mut body, 1.0);

        // F = ma, a = 10, v = at = 10
        assert!((body.velocity.x - 10.0).abs() < 1e-5);
    }

    #[test]
    fn test_semi_implicit_euler() {
        let integrator = Integrator::new(IntegratorType::SemiImplicitEuler);
        let mut body = RigidBody::new(1.0);
        body.apply_force(XYZ::new(10.0, 0.0, 0.0));
        body.linear_damping = 0.0; // 无阻尼

        integrator.integrate(&mut body, 1.0);

        // 半隐式欧拉应该更稳定
        assert!((body.velocity.x - 10.0).abs() < 1e-5);
        assert!((body.position.x - 10.0).abs() < 1e-5);
    }

    #[test]
    fn test_rk4_integration() {
        let integrator = Integrator::new(IntegratorType::RungeKutta4);
        let mut body = RigidBody::new(1.0);
        body.apply_force(XYZ::new(10.0, 0.0, 0.0));
        body.linear_damping = 0.0; // 无阻尼

        integrator.integrate(&mut body, 1.0);

        // RK4 应该更精确
        assert!((body.velocity.x - 10.0).abs() < 1e-4);
    }

    #[test]
    fn test_verlet_integration() {
        let integrator = Integrator::new(IntegratorType::Verlet);
        let mut body = RigidBody::new(1.0);
        body.apply_force(XYZ::new(10.0, 0.0, 0.0));
        body.linear_damping = 0.0; // 无阻尼

        integrator.integrate(&mut body, 1.0);

        // Verlet 应该保持能量守恒
        assert!((body.velocity.x - 10.0).abs() < 1e-4);
    }

    #[test]
    fn test_static_body_no_integration() {
        let integrator = Integrator::new(IntegratorType::SemiImplicitEuler);
        let mut body = RigidBody::new_static();
        body.apply_force(XYZ::new(100.0, 0.0, 0.0));

        integrator.integrate(&mut body, 1.0);

        // 静态物体不应该移动
        assert_eq!(body.position, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(body.velocity, XYZ::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_integrator_comparison() {
        // 比较不同积分器的精度
        let dt = 0.1;
        let force = XYZ::new(10.0, 0.0, 0.0);

        let mut body_euler = RigidBody::new(1.0);
        body_euler.apply_force(force);
        body_euler.linear_damping = 0.0; // 无阻尼

        let mut body_semi = body_euler.clone();
        let mut body_rk4 = body_euler.clone();
        let mut body_verlet = body_euler.clone();

        Integrator::new(IntegratorType::Euler).integrate(&mut body_euler, dt);
        Integrator::new(IntegratorType::SemiImplicitEuler).integrate(&mut body_semi, dt);
        Integrator::new(IntegratorType::RungeKutta4).integrate(&mut body_rk4, dt);
        Integrator::new(IntegratorType::Verlet).integrate(&mut body_verlet, dt);

        // 所有积分器应该给出相似的结果
        assert!((body_euler.velocity.x - body_semi.velocity.x).abs() < 0.1);
        assert!((body_semi.velocity.x - body_rk4.velocity.x).abs() < 0.1);
        assert!((body_rk4.velocity.x - body_verlet.velocity.x).abs() < 0.1);
    }
}
