//! 刚体动力学
//!
//! 提供刚体的物理模拟，包括质量、惯性、力和力矩。

use crate::sleep::SleepTracker;
use rcmg_core::{Mat3, Quat, XYZ};

/// 刚体
///
/// 表示一个具有质量和惯性的刚体对象。
///
/// # 示例
///
/// ```
/// use rcmg_physics::rigidbody::RigidBody;
/// use rcmg_core::XYZ;
///
/// let mut body = RigidBody::new(1.0);
/// body.position = XYZ::new(0.0, 0.0, 0.0);
/// body.velocity = XYZ::new(1.0, 0.0, 0.0);
///
/// body.apply_force(XYZ::new(0.0, -9.8, 0.0));
/// body.integrate(0.016);
/// ```
#[derive(Debug, Clone)]
pub struct RigidBody {
    /// 质量（kg）
    pub mass: f32,
    /// 质量的倒数（用于优化计算）
    pub inv_mass: f32,

    /// 位置
    pub position: XYZ<f32>,
    /// 速度
    pub velocity: XYZ<f32>,
    /// 加速度
    pub acceleration: XYZ<f32>,

    /// 旋转（四元数）
    pub rotation: Quat<f32>,
    /// 角速度
    pub angular_velocity: XYZ<f32>,
    /// 角加速度
    pub angular_acceleration: XYZ<f32>,

    /// 惯性张量（局部空间）
    pub inertia_tensor: Mat3<f32>,
    /// 惯性张量的逆（局部空间）
    pub inv_inertia_tensor: Mat3<f32>,

    /// 累积的力
    pub force: XYZ<f32>,
    /// 累积的力矩
    pub torque: XYZ<f32>,

    /// 阻尼系数（线性）
    pub linear_damping: f32,
    /// 阻尼系数（角）
    pub angular_damping: f32,

    /// 休眠追踪器
    pub sleep_tracker: SleepTracker,
}

impl RigidBody {
    /// 创建新的刚体
    pub fn new(mass: f32) -> Self {
        let inv_mass = if mass > 0.0 { 1.0 / mass } else { 0.0 };

        Self {
            mass,
            inv_mass,
            position: XYZ::new(0.0, 0.0, 0.0),
            velocity: XYZ::new(0.0, 0.0, 0.0),
            acceleration: XYZ::new(0.0, 0.0, 0.0),
            rotation: Quat::identity(),
            angular_velocity: XYZ::new(0.0, 0.0, 0.0),
            angular_acceleration: XYZ::new(0.0, 0.0, 0.0),
            inertia_tensor: Mat3::identity(),
            inv_inertia_tensor: Mat3::identity(),
            force: XYZ::new(0.0, 0.0, 0.0),
            torque: XYZ::new(0.0, 0.0, 0.0),
            linear_damping: 0.01, // 轻微阻尼（1% 每秒）
            angular_damping: 0.01,
            sleep_tracker: SleepTracker::default(),
        }
    }

    /// 创建静态刚体（无限质量）
    pub fn new_static() -> Self {
        Self {
            mass: 0.0,
            inv_mass: 0.0,
            position: XYZ::new(0.0, 0.0, 0.0),
            velocity: XYZ::new(0.0, 0.0, 0.0),
            acceleration: XYZ::new(0.0, 0.0, 0.0),
            rotation: Quat::identity(),
            angular_velocity: XYZ::new(0.0, 0.0, 0.0),
            angular_acceleration: XYZ::new(0.0, 0.0, 0.0),
            inertia_tensor: Mat3::identity(),
            inv_inertia_tensor: Mat3::zero(),
            force: XYZ::new(0.0, 0.0, 0.0),
            torque: XYZ::new(0.0, 0.0, 0.0),
            linear_damping: 0.0, // 静态物体无阻尼
            angular_damping: 0.0,
            sleep_tracker: SleepTracker::default(),
        }
    }

    /// 设置球体的惯性张量
    pub fn set_sphere_inertia(&mut self, radius: f32) {
        let i = 0.4 * self.mass * radius * radius;
        self.inertia_tensor = Mat3::from_scale(XYZ::new(i, i, i));
        self.inv_inertia_tensor = Mat3::from_scale(XYZ::new(1.0 / i, 1.0 / i, 1.0 / i));
    }

    /// 设置长方体的惯性张量
    pub fn set_box_inertia(&mut self, half_extents: XYZ<f32>) -> &mut Self {
        let m = self.mass / 12.0;
        let x2 = half_extents.x * half_extents.x;
        let y2 = half_extents.y * half_extents.y;
        let z2 = half_extents.z * half_extents.z;

        let ix = m * (y2 + z2);
        let iy = m * (x2 + z2);
        let iz = m * (x2 + y2);

        self.inertia_tensor = Mat3::from_scale(XYZ::new(ix, iy, iz));
        self.inv_inertia_tensor = Mat3::from_scale(XYZ::new(1.0 / ix, 1.0 / iy, 1.0 / iz));
        self
    }

    /// 应用力
    pub fn apply_force(&mut self, force: XYZ<f32>) {
        self.force += force;
    }

    /// 在指定点应用力（产生力矩）
    pub fn apply_force_at_point(&mut self, force: XYZ<f32>, point: XYZ<f32>) {
        self.force += force;
        let r = point - self.position;
        self.torque += r.cross(force);
    }

    /// 应用力矩
    pub fn apply_torque(&mut self, torque: XYZ<f32>) {
        self.torque += torque;
    }

    /// 应用冲量
    pub fn apply_impulse(&mut self, impulse: XYZ<f32>) {
        self.velocity += impulse * self.inv_mass;
    }

    /// 在指定点应用冲量
    pub fn apply_impulse_at_point(&mut self, impulse: XYZ<f32>, point: XYZ<f32>) {
        self.velocity += impulse * self.inv_mass;
        let r = point - self.position;
        let angular_impulse = r.cross(impulse);
        self.angular_velocity += self.inv_inertia_tensor * angular_impulse;
    }

    /// 清除累积的力和力矩
    pub fn clear_forces(&mut self) {
        self.force = XYZ::new(0.0, 0.0, 0.0);
        self.torque = XYZ::new(0.0, 0.0, 0.0);
    }

    /// 积分（更新位置和速度）
    pub fn integrate(&mut self, dt: f32) {
        if self.inv_mass == 0.0 {
            return; // 静态物体不移动
        }

        // 线性运动
        self.acceleration = self.force * self.inv_mass;
        self.velocity += self.acceleration * dt;
        // 正确的阻尼：使用指数衰减 v *= exp(-damping * dt)
        // 近似：v *= (1 - damping * dt) 当 damping * dt << 1
        let damping_factor = (1.0 - self.linear_damping * dt).max(0.0);
        self.velocity *= damping_factor;
        self.position += self.velocity * dt;

        // 角运动
        self.angular_acceleration = self.inv_inertia_tensor * self.torque;
        self.angular_velocity += self.angular_acceleration * dt;
        let angular_damping_factor = (1.0 - self.angular_damping * dt).max(0.0);
        self.angular_velocity *= angular_damping_factor;

        // 更新旋转
        let angular_quat = Quat::from_xyzw(
            self.angular_velocity.x * dt * 0.5,
            self.angular_velocity.y * dt * 0.5,
            self.angular_velocity.z * dt * 0.5,
            0.0,
        );
        self.rotation = (self.rotation + angular_quat * self.rotation).normalize();

        // 清除力
        self.clear_forces();
    }

    /// 获取动能
    pub fn kinetic_energy(&self) -> f32 {
        let linear = 0.5 * self.mass * self.velocity.length_squared();
        let angular = 0.5
            * self
                .angular_velocity
                .dot(self.inertia_tensor * self.angular_velocity);
        linear + angular
    }

    /// 获取动量
    pub fn momentum(&self) -> XYZ<f32> {
        self.velocity * self.mass
    }

    /// 获取角动量
    pub fn angular_momentum(&self) -> XYZ<f32> {
        self.inertia_tensor * self.angular_velocity
    }

    /// 判断是否为静态物体
    pub fn is_static(&self) -> bool {
        self.inv_mass == 0.0
    }

    /// 判断是否处于休眠状态
    pub fn is_sleeping(&self) -> bool {
        self.sleep_tracker.is_sleeping()
    }

    /// 唤醒刚体
    pub fn wake(&mut self) {
        self.sleep_tracker.wake();
    }

    /// 更新休眠状态
    pub fn update_sleep(&mut self, dt: f32) {
        // 静态物体不参与休眠系统
        if self.is_static() {
            return;
        }

        self.sleep_tracker
            .update(self.velocity, self.angular_velocity, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rigidbody_creation() {
        let body = RigidBody::new(1.0);
        assert_eq!(body.mass, 1.0);
        assert_eq!(body.inv_mass, 1.0);
    }

    #[test]
    fn test_static_rigidbody() {
        let body = RigidBody::new_static();
        assert_eq!(body.mass, 0.0);
        assert_eq!(body.inv_mass, 0.0);
        assert!(body.is_static());
    }

    #[test]
    fn test_apply_force() {
        let mut body = RigidBody::new(1.0);
        body.apply_force(XYZ::new(10.0, 0.0, 0.0));

        assert_eq!(body.force, XYZ::new(10.0, 0.0, 0.0));
    }

    #[test]
    fn test_integrate_position() {
        let mut body = RigidBody::new(1.0);
        body.velocity = XYZ::new(1.0, 0.0, 0.0);
        body.linear_damping = 0.0; // 无阻尼

        body.integrate(1.0);

        assert!((body.position.x - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_integrate_with_force() {
        let mut body = RigidBody::new(1.0);
        body.apply_force(XYZ::new(10.0, 0.0, 0.0));
        body.linear_damping = 0.0; // 无阻尼

        body.integrate(1.0);

        // F = ma, a = 10, v = at = 10, x = 0.5*a*t^2 + v0*t = 5
        assert!((body.velocity.x - 10.0).abs() < 1e-5);
        assert!((body.position.x - 10.0).abs() < 1e-5);
    }

    #[test]
    fn test_kinetic_energy() {
        let mut body = RigidBody::new(2.0);
        body.velocity = XYZ::new(3.0, 0.0, 0.0);

        let ke = body.kinetic_energy();
        // KE = 0.5 * m * v^2 = 0.5 * 2 * 9 = 9
        assert!((ke - 9.0).abs() < 1e-6);
    }

    #[test]
    fn test_momentum() {
        let mut body = RigidBody::new(2.0);
        body.velocity = XYZ::new(3.0, 0.0, 0.0);

        let momentum = body.momentum();
        assert_eq!(momentum, XYZ::new(6.0, 0.0, 0.0));
    }

    #[test]
    fn test_apply_impulse() {
        let mut body = RigidBody::new(2.0);
        body.apply_impulse(XYZ::new(10.0, 0.0, 0.0));

        // v = J / m = 10 / 2 = 5
        assert_eq!(body.velocity, XYZ::new(5.0, 0.0, 0.0));
    }

    #[test]
    fn test_static_body_no_movement() {
        let mut body = RigidBody::new_static();
        body.apply_force(XYZ::new(100.0, 0.0, 0.0));

        body.integrate(1.0);

        assert_eq!(body.position, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(body.velocity, XYZ::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_set_box_inertia() {
        let mut body = RigidBody::new(12.0);
        body.set_box_inertia(XYZ::new(1.0, 1.0, 1.0));

        // 对于单位立方体，I = m/12 * (h^2 + d^2)
        // I = 12/12 * (1 + 1) = 2
        assert!((body.inertia_tensor.x_axis.x - 2.0).abs() < 1e-5);
    }

    #[test]
    fn test_damping() {
        let mut body = RigidBody::new(1.0);
        body.velocity = XYZ::new(10.0, 0.0, 0.0);
        body.linear_damping = 0.1; // 10% 阻尼每秒

        body.integrate(1.0);

        // 速度应该减小到 10 * (1 - 0.1 * 1.0) = 9.0
        assert!((body.velocity.x - 9.0).abs() < 1e-5);
    }
}
