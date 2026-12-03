//! Contact constraints for collision response
//!
//! Handles contact points, friction, and restitution in physics simulation.

use rcmg_core::XYZ;

/// Type alias for f32 vectors
type Vec3 = XYZ<f32>;

/// Contact point between two bodies
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactPoint {
    /// Contact position in world space
    pub position: Vec3,

    /// Contact normal (from body B to body A)
    pub normal: Vec3,

    /// Penetration depth (negative = separation)
    pub penetration: f32,

    /// Tangent direction 1 (perpendicular to normal)
    pub tangent1: Vec3,

    /// Tangent direction 2 (perpendicular to normal and tangent1)
    pub tangent2: Vec3,
}

impl ContactPoint {
    /// Create a new contact point
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_constraints::contact::ContactPoint;
    /// use rcmg_core::XYZ;
    ///
    /// let contact = ContactPoint::new(
    ///     XYZ::new(0.0, 0.0, 0.0),
    ///     XYZ::new(0.0, 1.0, 0.0),
    ///     -0.1,
    /// );
    /// ```
    pub fn new(position: Vec3, normal: Vec3, penetration: f32) -> Self {
        // Compute tangent vectors using Gram-Schmidt orthogonalization
        let normal = normal.normalize();

        // Choose an arbitrary vector not parallel to normal
        let arbitrary = if normal.y.abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };

        let tangent1 = (arbitrary - normal * normal.dot(arbitrary)).normalize();
        let tangent2 = normal.cross(tangent1);

        Self {
            position,
            normal,
            penetration,
            tangent1,
            tangent2,
        }
    }

    /// Check if this is a separating contact (no penetration)
    pub fn is_separating(&self) -> bool {
        self.penetration >= 0.0
    }
}

/// Contact constraint for collision response
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactConstraint {
    /// Contact point
    pub contact: ContactPoint,

    /// Coefficient of restitution (0 = inelastic, 1 = elastic)
    pub restitution: f32,

    /// Coefficient of friction (0 = frictionless)
    pub friction: f32,

    /// Relative velocity at contact point (before collision)
    pub relative_velocity: Vec3,
}

impl ContactConstraint {
    /// Create a new contact constraint
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_constraints::contact::{ContactPoint, ContactConstraint};
    /// use rcmg_core::XYZ;
    ///
    /// let contact = ContactPoint::new(
    ///     XYZ::new(0.0, 0.0, 0.0),
    ///     XYZ::new(0.0, 1.0, 0.0),
    ///     -0.1,
    /// );
    ///
    /// let constraint = ContactConstraint::new(
    ///     contact,
    ///     0.5,  // restitution
    ///     0.3,  // friction
    ///     XYZ::new(0.0, -1.0, 0.0),  // relative velocity
    /// );
    /// ```
    pub fn new(
        contact: ContactPoint,
        restitution: f32,
        friction: f32,
        relative_velocity: Vec3,
    ) -> Self {
        Self {
            contact,
            restitution: restitution.clamp(0.0, 1.0),
            friction: friction.max(0.0),
            relative_velocity,
        }
    }

    /// Compute the normal impulse magnitude
    ///
    /// Returns the impulse magnitude needed to resolve penetration
    pub fn compute_normal_impulse(&self, inv_mass_sum: f32) -> f32 {
        if inv_mass_sum <= 0.0 {
            return 0.0;
        }

        // Relative velocity along normal
        let v_rel_normal = self.relative_velocity.dot(self.contact.normal);

        // Impulse magnitude (with restitution)
        let impulse = -(1.0 + self.restitution) * v_rel_normal / inv_mass_sum;

        // Only apply impulse if objects are approaching
        impulse.max(0.0)
    }

    /// Compute the friction impulse magnitude
    ///
    /// Returns the impulse magnitude for friction (tangential)
    pub fn compute_friction_impulse(&self, normal_impulse: f32, inv_mass_sum: f32) -> (f32, f32) {
        if inv_mass_sum <= 0.0 || normal_impulse <= 0.0 {
            return (0.0, 0.0);
        }

        // Relative velocity along tangents
        let v_rel_tangent1 = self.relative_velocity.dot(self.contact.tangent1);
        let v_rel_tangent2 = self.relative_velocity.dot(self.contact.tangent2);

        // Friction impulse (Coulomb friction model)
        let max_friction = self.friction * normal_impulse;

        let impulse1 = (-v_rel_tangent1 / inv_mass_sum).clamp(-max_friction, max_friction);
        let impulse2 = (-v_rel_tangent2 / inv_mass_sum).clamp(-max_friction, max_friction);

        (impulse1, impulse2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_contact_point_creation() {
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);

        assert_relative_eq!(contact.normal.length(), 1.0, epsilon = 1e-6);
        assert_relative_eq!(contact.tangent1.length(), 1.0, epsilon = 1e-6);
        assert_relative_eq!(contact.tangent2.length(), 1.0, epsilon = 1e-6);

        // Check orthogonality
        assert_relative_eq!(contact.normal.dot(contact.tangent1), 0.0, epsilon = 1e-6);
        assert_relative_eq!(contact.normal.dot(contact.tangent2), 0.0, epsilon = 1e-6);
        assert_relative_eq!(contact.tangent1.dot(contact.tangent2), 0.0, epsilon = 1e-6);
    }

    #[test]
    fn test_contact_is_separating() {
        let separating = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), 0.1);
        assert!(separating.is_separating());

        let penetrating = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        assert!(!penetrating.is_separating());
    }

    #[test]
    fn test_contact_constraint_creation() {
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.5, 0.3, Vec3::new(0.0, -1.0, 0.0));

        assert_eq!(constraint.restitution, 0.5);
        assert_eq!(constraint.friction, 0.3);
    }

    #[test]
    fn test_normal_impulse_computation() {
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.5, 0.3, Vec3::new(0.0, -1.0, 0.0));

        let inv_mass_sum = 2.0; // 1/m1 + 1/m2
        let impulse = constraint.compute_normal_impulse(inv_mass_sum);

        // Impulse should be positive (pushing apart)
        assert!(impulse > 0.0);
    }

    #[test]
    fn test_friction_impulse_computation() {
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(
            contact,
            0.5,
            0.3,
            Vec3::new(1.0, -1.0, 0.0), // Sliding along x
        );

        let inv_mass_sum = 2.0;
        let normal_impulse = constraint.compute_normal_impulse(inv_mass_sum);
        let (friction1, _friction2) =
            constraint.compute_friction_impulse(normal_impulse, inv_mass_sum);

        // Friction should oppose sliding
        assert!(friction1.abs() > 0.0);
    }

    #[test]
    fn test_contact_zero_penetration() {
        // 边界条件：零穿透深度
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), 0.0);
        assert!(contact.is_separating());
    }

    #[test]
    fn test_contact_deep_penetration() {
        // 边界条件：深度穿透
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -10.0);
        assert!(!contact.is_separating());
        assert_eq!(contact.penetration, -10.0);
    }

    #[test]
    fn test_normal_impulse_zero_mass() {
        // 边界条件：零质量和（静态物体）
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.5, 0.3, Vec3::new(0.0, -1.0, 0.0));

        let impulse = constraint.compute_normal_impulse(0.0);
        assert_eq!(impulse, 0.0);
    }

    #[test]
    fn test_normal_impulse_separating() {
        // 边界条件：物体正在分离
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.5, 0.3, Vec3::new(0.0, 1.0, 0.0));

        let impulse = constraint.compute_normal_impulse(2.0);
        // 分离时不应施加冲量
        assert_eq!(impulse, 0.0);
    }

    #[test]
    fn test_restitution_clamping() {
        // 边界条件：恢复系数超出范围
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 2.0, 0.3, Vec3::ZERO);
        assert_eq!(constraint.restitution, 1.0);

        let constraint2 = ContactConstraint::new(contact, -0.5, 0.3, Vec3::ZERO);
        assert_eq!(constraint2.restitution, 0.0);
    }

    #[test]
    fn test_friction_clamping() {
        // 边界条件：负摩擦系数
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.5, -0.3, Vec3::ZERO);
        assert_eq!(constraint.friction, 0.0);
    }

    #[test]
    fn test_friction_impulse_zero_normal() {
        // 边界条件：零法向冲量
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.5, 0.3, Vec3::new(1.0, 0.0, 0.0));

        let (friction1, friction2) = constraint.compute_friction_impulse(0.0, 2.0);
        assert_eq!(friction1, 0.0);
        assert_eq!(friction2, 0.0);
    }

    #[test]
    fn test_tangent_orthogonality_x_normal() {
        // 测试 X 轴法向量的切向量正交性
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), -0.1);
        assert_relative_eq!(contact.normal.dot(contact.tangent1), 0.0, epsilon = 1e-6);
        assert_relative_eq!(contact.normal.dot(contact.tangent2), 0.0, epsilon = 1e-6);
        assert_relative_eq!(contact.tangent1.dot(contact.tangent2), 0.0, epsilon = 1e-6);
    }

    #[test]
    fn test_tangent_orthogonality_z_normal() {
        // 测试 Z 轴法向量的切向量正交性
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), -0.1);
        assert_relative_eq!(contact.normal.dot(contact.tangent1), 0.0, epsilon = 1e-6);
        assert_relative_eq!(contact.normal.dot(contact.tangent2), 0.0, epsilon = 1e-6);
        assert_relative_eq!(contact.tangent1.dot(contact.tangent2), 0.0, epsilon = 1e-6);
    }

    #[test]
    fn test_perfect_elastic_collision() {
        // 边界条件：完全弹性碰撞（恢复系数 = 1）
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 1.0, 0.0, Vec3::new(0.0, -1.0, 0.0));

        let impulse = constraint.compute_normal_impulse(2.0);
        // 完全弹性碰撞的冲量应该是 2 * v / inv_mass_sum
        assert_relative_eq!(impulse, 1.0, epsilon = 1e-6);
    }

    #[test]
    fn test_perfect_inelastic_collision() {
        // 边界条件：完全非弹性碰撞（恢复系数 = 0）
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.0, 0.0, Vec3::new(0.0, -1.0, 0.0));

        let impulse = constraint.compute_normal_impulse(2.0);
        // 完全非弹性碰撞的冲量应该是 v / inv_mass_sum
        assert_relative_eq!(impulse, 0.5, epsilon = 1e-6);
    }

    #[test]
    fn test_zero_relative_velocity() {
        // 边界条件：零相对速度
        let contact = ContactPoint::new(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), -0.1);
        let constraint = ContactConstraint::new(contact, 0.5, 0.3, Vec3::ZERO);

        let impulse = constraint.compute_normal_impulse(2.0);
        assert_eq!(impulse, 0.0);
    }
}
