//! 摩擦模型实现
//!
//! 支持 Coulomb 摩擦模型（静摩擦 + 动摩擦）
use rcmg_core::XYZ;

/// 摩擦系数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrictionCoefficients {
    /// 静摩擦系数 (μ_s)
    pub static_friction: f32,
    /// 动摩擦系数 (μ_k)
    pub kinetic_friction: f32,
}

impl FrictionCoefficients {
    /// 创建新的摩擦系数
    pub fn new(static_friction: f32, kinetic_friction: f32) -> Self {
        debug_assert!(static_friction >= 0.0, "静摩擦系数必须非负");
        debug_assert!(kinetic_friction >= 0.0, "动摩擦系数必须非负");
        debug_assert!(
            static_friction >= kinetic_friction,
            "静摩擦系数应大于等于动摩擦系数"
        );

        Self {
            static_friction,
            kinetic_friction,
        }
    }

    /// 预定义材质：木头
    pub fn wood() -> Self {
        Self::new(0.4, 0.3)
    }

    /// 预定义材质：金属
    pub fn metal() -> Self {
        Self::new(0.6, 0.4)
    }

    /// 预定义材质：冰
    pub fn ice() -> Self {
        Self::new(0.1, 0.05)
    }

    /// 预定义材质：橡胶
    pub fn rubber() -> Self {
        Self::new(1.0, 0.8)
    }
}

/// Coulomb 摩擦模型
#[derive(Debug)]
pub struct CoulombFriction {
    /// 摩擦系数
    pub coefficients: FrictionCoefficients,
    /// 静摩擦速度阈值（低于此速度使用静摩擦）
    pub static_threshold: f32,
}

impl CoulombFriction {
    /// 创建新的 Coulomb 摩擦模型
    pub fn new(coefficients: FrictionCoefficients) -> Self {
        Self {
            coefficients,
            static_threshold: 0.01, // 1 cm/s
        }
    }

    /// 计算摩擦力
    ///
    /// # 参数
    /// - `normal_force`: 法向力大小（正值）
    /// - `relative_velocity`: 相对速度（切向）
    ///
    /// # 返回
    /// 摩擦力向量（与相对速度方向相反）
    pub fn compute_friction_force(
        &self,
        normal_force: f32,
        relative_velocity: XYZ<f32>,
    ) -> XYZ<f32> {
        let speed = relative_velocity.length();

        if speed < self.static_threshold {
            // 静摩擦：完全抵消切向速度
            // 但不能超过最大静摩擦力
            let max_static_force = self.coefficients.static_friction * normal_force;
            let required_force = relative_velocity * (-1.0); // 完全抵消

            if required_force.length() <= max_static_force {
                required_force
            } else {
                // 超过最大静摩擦力，进入动摩擦
                let direction = relative_velocity * (1.0 / speed);
                direction * (-self.coefficients.kinetic_friction * normal_force)
            }
        } else {
            // 动摩擦：与速度方向相反
            let direction = relative_velocity * (1.0 / speed);
            direction * (-self.coefficients.kinetic_friction * normal_force)
        }
    }

    /// 计算摩擦冲量（用于约束求解器）
    ///
    /// # 参数
    /// - `normal_impulse`: 法向冲量大小（正值）
    /// - `tangent_velocity`: 切向相对速度
    /// - `dt`: 时间步长
    ///
    /// # 返回
    /// 摩擦冲量向量
    pub fn compute_friction_impulse(
        &self,
        normal_impulse: f32,
        tangent_velocity: XYZ<f32>,
        _dt: f32,
    ) -> XYZ<f32> {
        let speed = tangent_velocity.length();

        if speed < self.static_threshold {
            // 静摩擦：尝试完全抵消切向速度
            let max_static_impulse = self.coefficients.static_friction * normal_impulse;
            let required_impulse = tangent_velocity * (-1.0);

            if required_impulse.length() <= max_static_impulse {
                required_impulse
            } else {
                let direction = tangent_velocity * (1.0 / speed);
                direction * (-self.coefficients.kinetic_friction * normal_impulse)
            }
        } else {
            // 动摩擦
            let direction = tangent_velocity * (1.0 / speed);
            direction * (-self.coefficients.kinetic_friction * normal_impulse)
        }
    }
}

impl Default for CoulombFriction {
    fn default() -> Self {
        Self::new(FrictionCoefficients::new(0.5, 0.3))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_friction_coefficients() {
        let wood = FrictionCoefficients::wood();
        assert_eq!(wood.static_friction, 0.4);
        assert_eq!(wood.kinetic_friction, 0.3);

        let metal = FrictionCoefficients::metal();
        assert!(metal.static_friction >= metal.kinetic_friction);
    }

    #[test]
    fn test_static_friction() {
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        let slow_velocity = XYZ::new(0.005, 0.0, 0.0); // 低于阈值

        let force = friction.compute_friction_force(normal_force, slow_velocity);

        // 静摩擦应完全抵消速度
        assert!((force.x + 0.005).abs() < 1e-6);
        assert_eq!(force.y, 0.0);
        assert_eq!(force.z, 0.0);
    }

    #[test]
    fn test_kinetic_friction() {
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        let fast_velocity = XYZ::new(1.0, 0.0, 0.0); // 高于阈值

        let force = friction.compute_friction_force(normal_force, fast_velocity);

        // 动摩擦力 = μ_k * N = 0.3 * 10 = 3.0
        // 方向与速度相反
        assert!((force.x + 3.0).abs() < 1e-6);
        assert_eq!(force.y, 0.0);
        assert_eq!(force.z, 0.0);
    }

    #[test]
    fn test_friction_direction() {
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        let velocity = XYZ::new(0.6, 0.8, 0.0); // 长度 = 1.0

        let force = friction.compute_friction_force(normal_force, velocity);

        // 摩擦力应与速度方向相反
        let dot = force.dot(velocity);
        assert!(dot < 0.0, "摩擦力应与速度方向相反");

        // 摩擦力大小 = μ_k * N = 3.0
        assert!((force.length() - 3.0).abs() < 1e-5);
    }

    #[test]
    fn test_friction_impulse() {
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_impulse = 5.0;
        let tangent_velocity = XYZ::new(2.0, 0.0, 0.0);
        let dt = 0.016;

        let impulse = friction.compute_friction_impulse(normal_impulse, tangent_velocity, dt);

        // 动摩擦冲量 = μ_k * normal_impulse = 0.3 * 5.0 = 1.5
        assert!((impulse.x + 1.5).abs() < 1e-6);
        assert_eq!(impulse.y, 0.0);
        assert_eq!(impulse.z, 0.0);
    }

    #[test]
    fn test_static_friction_limit() {
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        // 慢速但需要的力超过最大静摩擦力
        let velocity = XYZ::new(0.005, 0.0, 0.0);

        // 手动设置一个很小的静摩擦系数来测试边界
        let mut friction_low = friction;
        friction_low.coefficients.static_friction = 0.0001;

        let force = friction_low.compute_friction_force(normal_force, velocity);

        // 应该切换到动摩擦
        let expected = -0.3 * normal_force; // μ_k * N
        assert!((force.x - expected).abs() < 1e-5);
    }

    #[test]
    fn test_zero_normal_force() {
        // 边界条件：零法向力
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 0.0;
        let velocity = XYZ::new(1.0, 0.0, 0.0);

        let force = friction.compute_friction_force(normal_force, velocity);
        assert_eq!(force, XYZ::ZERO);
    }

    #[test]
    fn test_zero_velocity() {
        // 边界条件：零速度
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        let velocity = XYZ::ZERO;

        let force = friction.compute_friction_force(normal_force, velocity);
        assert_eq!(force, XYZ::ZERO);
    }

    #[test]
    fn test_friction_at_threshold() {
        // 边界条件：速度刚好在阈值处
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        let velocity = XYZ::new(friction.static_threshold, 0.0, 0.0);

        let force = friction.compute_friction_force(normal_force, velocity);
        // 在阈值处可能是静摩擦或动摩擦
        assert!(force.length() <= 0.5 * normal_force);
    }

    #[test]
    fn test_very_high_velocity() {
        // 数值稳定性：极高速度
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        let velocity = XYZ::new(1000.0, 0.0, 0.0);

        let force = friction.compute_friction_force(normal_force, velocity);
        // 动摩擦力应该是 μ_k * N，与速度大小无关
        assert!((force.length() - 3.0).abs() < 1e-4);
    }

    #[test]
    fn test_friction_3d_direction() {
        // 3D 方向测试
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_force = 10.0;
        let velocity = XYZ::new(0.6, 0.8, 0.0).normalize();

        let force = friction.compute_friction_force(normal_force, velocity);
        // 摩擦力应与速度方向相反
        assert!(force.dot(velocity) < 0.0);
    }

    #[test]
    fn test_equal_friction_coefficients() {
        // 边界条件：静摩擦等于动摩擦
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.5));
        let normal_force = 10.0;
        let velocity = XYZ::new(1.0, 0.0, 0.0);

        let force = friction.compute_friction_force(normal_force, velocity);
        assert!((force.length() - 5.0).abs() < 1e-5);
    }

    #[test]
    fn test_zero_friction_coefficients() {
        // 边界条件：零摩擦系数（无摩擦表面）
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.0, 0.0));
        let normal_force = 10.0;
        let velocity = XYZ::new(1.0, 0.0, 0.0);

        let force = friction.compute_friction_force(normal_force, velocity);
        assert_eq!(force, XYZ::ZERO);
    }

    #[test]
    fn test_very_high_friction() {
        // 边界条件：极高摩擦系数
        let friction = CoulombFriction::new(FrictionCoefficients::new(10.0, 8.0));
        let normal_force = 10.0;
        let velocity = XYZ::new(1.0, 0.0, 0.0);

        let force = friction.compute_friction_force(normal_force, velocity);
        // 动摩擦力 = 8.0 * 10.0 = 80.0
        assert!((force.length() - 80.0).abs() < 1e-4);
    }

    #[test]
    fn test_friction_impulse_zero_velocity() {
        // 边界条件：零切向速度的冲量
        let friction = CoulombFriction::new(FrictionCoefficients::new(0.5, 0.3));
        let normal_impulse = 5.0;
        let tangent_velocity = XYZ::ZERO;
        let dt = 0.016;

        let impulse = friction.compute_friction_impulse(normal_impulse, tangent_velocity, dt);
        assert_eq!(impulse, XYZ::ZERO);
    }
}
