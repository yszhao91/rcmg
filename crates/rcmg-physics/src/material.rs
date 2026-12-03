/// 物理材质系统
///
/// 定义物体的物理属性（摩擦系数、恢复系数、密度等）
use rcmg_constraints::FrictionCoefficients;

/// 物理材质
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhysicsMaterial {
    /// 摩擦系数
    pub friction: FrictionCoefficients,
    /// 恢复系数（弹性系数，0 = 完全非弹性，1 = 完全弹性）
    pub restitution: f32,
    /// 密度 (kg/m³)
    pub density: f32,
}

impl PhysicsMaterial {
    /// 创建新的物理材质
    pub fn new(friction: FrictionCoefficients, restitution: f32, density: f32) -> Self {
        debug_assert!(
            (0.0..=1.0).contains(&restitution),
            "恢复系数必须在 [0, 1] 范围内"
        );
        debug_assert!(density > 0.0, "密度必须为正值");

        Self {
            friction,
            restitution,
            density,
        }
    }

    /// 预定义材质：木头
    pub fn wood() -> Self {
        Self::new(
            FrictionCoefficients::wood(),
            0.4,   // 中等弹性
            600.0, // kg/m³
        )
    }

    /// 预定义材质：金属（钢）
    pub fn metal() -> Self {
        Self::new(
            FrictionCoefficients::metal(),
            0.5,    // 较高弹性
            7850.0, // kg/m³
        )
    }

    /// 预定义材质：冰
    pub fn ice() -> Self {
        Self::new(
            FrictionCoefficients::ice(),
            0.3,   // 较低弹性
            917.0, // kg/m³
        )
    }

    /// 预定义材质：橡胶
    pub fn rubber() -> Self {
        Self::new(
            FrictionCoefficients::rubber(),
            0.8,    // 高弹性
            1100.0, // kg/m³
        )
    }

    /// 预定义材质：混凝土
    pub fn concrete() -> Self {
        Self::new(
            FrictionCoefficients::new(0.7, 0.5),
            0.2,    // 低弹性
            2400.0, // kg/m³
        )
    }

    /// 预定义材质：玻璃
    pub fn glass() -> Self {
        Self::new(
            FrictionCoefficients::new(0.4, 0.3),
            0.6,    // 较高弹性
            2500.0, // kg/m³
        )
    }

    /// 组合两个材质的摩擦系数（几何平均）
    pub fn combine_friction(mat_a: &Self, mat_b: &Self) -> FrictionCoefficients {
        let static_friction =
            (mat_a.friction.static_friction * mat_b.friction.static_friction).sqrt();
        let kinetic_friction =
            (mat_a.friction.kinetic_friction * mat_b.friction.kinetic_friction).sqrt();

        FrictionCoefficients::new(static_friction, kinetic_friction)
    }

    /// 组合两个材质的恢复系数（取最大值）
    pub fn combine_restitution(mat_a: &Self, mat_b: &Self) -> f32 {
        mat_a.restitution.max(mat_b.restitution)
    }
}

impl Default for PhysicsMaterial {
    fn default() -> Self {
        Self::new(FrictionCoefficients::new(0.5, 0.3), 0.5, 1000.0)
    }
}

/// 材质组合规则
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialCombineMode {
    /// 几何平均（默认）
    Average,
    /// 取最小值
    Minimum,
    /// 取最大值
    Maximum,
    /// 算术平均
    Multiply,
}

impl MaterialCombineMode {
    /// 组合两个值
    pub fn combine(&self, a: f32, b: f32) -> f32 {
        match self {
            MaterialCombineMode::Average => (a * b).sqrt(),
            MaterialCombineMode::Minimum => a.min(b),
            MaterialCombineMode::Maximum => a.max(b),
            MaterialCombineMode::Multiply => (a + b) * 0.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_material_creation() {
        let mat = PhysicsMaterial::new(FrictionCoefficients::new(0.5, 0.3), 0.5, 1000.0);

        assert_eq!(mat.friction.static_friction, 0.5);
        assert_eq!(mat.friction.kinetic_friction, 0.3);
        assert_eq!(mat.restitution, 0.5);
        assert_eq!(mat.density, 1000.0);
    }

    #[test]
    fn test_predefined_materials() {
        let wood = PhysicsMaterial::wood();
        assert_eq!(wood.friction.static_friction, 0.4);
        assert_eq!(wood.restitution, 0.4);

        let metal = PhysicsMaterial::metal();
        assert_eq!(metal.friction.static_friction, 0.6);
        assert_eq!(metal.restitution, 0.5);

        let ice = PhysicsMaterial::ice();
        assert_eq!(ice.friction.static_friction, 0.1);
        assert_eq!(ice.restitution, 0.3);

        let rubber = PhysicsMaterial::rubber();
        assert_eq!(rubber.friction.static_friction, 1.0);
        assert_eq!(rubber.restitution, 0.8);
    }

    #[test]
    fn test_combine_friction() {
        let wood = PhysicsMaterial::wood();
        let metal = PhysicsMaterial::metal();

        let combined = PhysicsMaterial::combine_friction(&wood, &metal);

        // 几何平均：sqrt(0.4 * 0.6) ≈ 0.4899
        assert!((combined.static_friction - 0.4899).abs() < 0.001);
        // 几何平均：sqrt(0.3 * 0.4) ≈ 0.3464
        assert!((combined.kinetic_friction - 0.3464).abs() < 0.001);
    }

    #[test]
    fn test_combine_restitution() {
        let wood = PhysicsMaterial::wood();
        let metal = PhysicsMaterial::metal();

        let combined = PhysicsMaterial::combine_restitution(&wood, &metal);

        // 取最大值：max(0.4, 0.5) = 0.5
        assert_eq!(combined, 0.5);
    }

    #[test]
    fn test_combine_mode_average() {
        let mode = MaterialCombineMode::Average;
        let result = mode.combine(0.4, 0.6);
        assert!((result - 0.4899).abs() < 0.001);
    }

    #[test]
    fn test_combine_mode_minimum() {
        let mode = MaterialCombineMode::Minimum;
        let result = mode.combine(0.4, 0.6);
        assert_eq!(result, 0.4);
    }

    #[test]
    fn test_combine_mode_maximum() {
        let mode = MaterialCombineMode::Maximum;
        let result = mode.combine(0.4, 0.6);
        assert_eq!(result, 0.6);
    }

    #[test]
    fn test_combine_mode_multiply() {
        let mode = MaterialCombineMode::Multiply;
        let result = mode.combine(0.4, 0.6);
        assert_eq!(result, 0.5);
    }

    #[test]
    fn test_default_material() {
        let mat = PhysicsMaterial::default();
        assert_eq!(mat.friction.static_friction, 0.5);
        assert_eq!(mat.restitution, 0.5);
        assert_eq!(mat.density, 1000.0);
    }
}
