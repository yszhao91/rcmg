//! Jacobian matrix computation for constraints
//!
//! The Jacobian matrix relates constraint violations to body velocities.
//!
//! ## 关于 Jacobian 类型
//!
//! RCMG 中有多个 Jacobian 类型，用途不同：
//! - [`ConstraintJacobian`]: 约束求解专用（1×12 向量，双刚体）
//! - `rcmg_robot::RobotJacobian`: 机器人运动学专用（6×n 矩阵）
//! - `rcmg_linalg::Jacobian3`: 通用 3×3 雅可比矩阵
//! - `rcmg_linalg::Jacobian6`: 通用 6×6 雅可比矩阵

use crate::inertia::InertiaTensor;
use rcmg_core::XYZ;

/// Type alias for f32 vectors
type Vec3 = XYZ<f32>;

/// 约束雅可比矩阵（双刚体约束）
///
/// 表示约束对两个刚体速度的偏导数：
/// J = [J_linear_A, J_angular_A, J_linear_B, J_angular_B]
///
/// 用于约束求解器计算有效质量和冲量。
///
/// ## 示例
/// ```
/// use rcmg_constraints::solver::jacobian::ConstraintJacobian;
/// use rcmg_core::XYZ;
///
/// let normal = XYZ::new(0.0, 1.0, 0.0);
/// let r_a = XYZ::new(1.0, 0.0, 0.0);
/// let r_b = XYZ::new(-1.0, 0.0, 0.0);
/// let jac = ConstraintJacobian::point_to_point(r_a, r_b, normal);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct ConstraintJacobian {
    /// Linear velocity component for body A
    pub linear_a: Vec3,

    /// Angular velocity component for body A
    pub angular_a: Vec3,

    /// Linear velocity component for body B
    pub linear_b: Vec3,

    /// Angular velocity component for body B
    pub angular_b: Vec3,
}

impl ConstraintJacobian {
    /// Create a new Jacobian matrix
    pub fn new(linear_a: Vec3, angular_a: Vec3, linear_b: Vec3, angular_b: Vec3) -> Self {
        Self {
            linear_a,
            angular_a,
            linear_b,
            angular_b,
        }
    }

    /// Compute Jacobian for a point-to-point constraint
    ///
    /// # Arguments
    ///
    /// * `r_a` - Vector from body A's center of mass to constraint point
    /// * `r_b` - Vector from body B's center of mass to constraint point
    /// * `normal` - Constraint direction (unit vector)
    pub fn point_to_point(r_a: Vec3, r_b: Vec3, normal: Vec3) -> Self {
        Self {
            linear_a: -normal,
            angular_a: -r_a.cross(normal),
            linear_b: normal,
            angular_b: r_b.cross(normal),
        }
    }

    /// Compute Jacobian for a point-on-plane constraint
    ///
    /// Constraint: (p_B - p_plane) · normal = 0
    ///
    /// # Arguments
    ///
    /// * `r_a` - Vector from body A's COM to a point on the plane
    /// * `r_b` - Vector from body B's COM to the constrained point
    /// * `plane_normal` - Normal vector of the plane (in world space)
    pub fn point_on_plane(r_a: Vec3, r_b: Vec3, plane_normal: Vec3) -> Self {
        Self {
            linear_a: -plane_normal,
            angular_a: -r_a.cross(plane_normal),
            linear_b: plane_normal,
            angular_b: r_b.cross(plane_normal),
        }
    }

    /// Compute Jacobian for a point-on-line constraint
    ///
    /// Constraint: (p_B - p_line) × line_dir = 0
    ///
    /// # Arguments
    ///
    /// * `r_a` - Vector from body A's COM to a point on the line
    /// * `r_b` - Vector from body B's COM to the constrained point
    /// * `_line_dir` - Direction vector of the line (for reference)
    /// * `perp_dir` - Perpendicular direction (one of two orthogonal to line_dir)
    pub fn point_on_line(r_a: Vec3, r_b: Vec3, _line_dir: Vec3, perp_dir: Vec3) -> Self {
        Self {
            linear_a: -perp_dir,
            angular_a: -r_a.cross(perp_dir),
            linear_b: perp_dir,
            angular_b: r_b.cross(perp_dir),
        }
    }

    /// Compute Jacobian for a parallel constraint
    ///
    /// Constraint: dir_A × dir_B = 0
    ///
    /// # Arguments
    ///
    /// * `dir_a` - Direction vector of body A
    /// * `dir_b` - Direction vector of body B
    /// * `perp_dir` - Perpendicular direction to both (cross product direction)
    pub fn parallel(dir_a: Vec3, dir_b: Vec3, perp_dir: Vec3) -> Self {
        let a_cross_perp = dir_a.cross(perp_dir);
        let b_cross_perp = dir_b.cross(perp_dir);

        Self {
            linear_a: Vec3::ZERO,
            angular_a: a_cross_perp,
            linear_b: Vec3::ZERO,
            angular_b: b_cross_perp,
        }
    }

    /// Compute Jacobian for a perpendicular constraint
    ///
    /// Constraint: dir_A · dir_B = 0
    ///
    /// Derivation:
    /// In small angle approximation, R(ω)v ≈ v + ω × v
    /// Constraint: (dir_A + ω_A × dir_A) · (dir_B + ω_B × dir_B) = 0
    /// Linearize: dir_A·dir_B + (ω_A × dir_A)·dir_B + dir_A·(ω_B × dir_B) = 0
    /// Using (a × b)·c = a·(b × c):
    ///   (ω_A × dir_A)·dir_B = ω_A · (dir_A × dir_B)
    ///   dir_A·(ω_B × dir_B) = ω_B · (dir_B × dir_A) = -ω_B · (dir_A × dir_B)
    ///
    /// So Jacobian: angular_a = dir_A × dir_B, angular_b = -(dir_A × dir_B)
    ///
    /// # Arguments
    ///
    /// * `dir_a` - Direction vector of body A
    /// * `dir_b` - Direction vector of body B
    pub fn perpendicular(dir_a: Vec3, dir_b: Vec3) -> Self {
        let cross = dir_a.cross(dir_b);
        Self {
            linear_a: Vec3::ZERO,
            angular_a: cross,
            linear_b: Vec3::ZERO,
            angular_b: -cross,
        }
    }

    /// Compute Jacobian for an angle constraint
    ///
    /// Constraint: dir_A · dir_B = cos(target_angle)
    ///
    /// Same Jacobian as perpendicular constraint, since both use the dot product.
    ///
    /// # Arguments
    ///
    /// * `dir_a` - Direction vector of body A
    /// * `dir_b` - Direction vector of body B
    /// * `target_angle` - Target angle between dir_a and dir_b
    pub fn angle(dir_a: Vec3, dir_b: Vec3, _target_angle: f32) -> Self {
        let cross = dir_a.cross(dir_b);
        Self {
            linear_a: Vec3::ZERO,
            angular_a: cross,
            linear_b: Vec3::ZERO,
            angular_b: -cross,
        }
    }

    /// Compute Jacobian for a distance constraint
    ///
    /// Constraint: |p_B - p_A| = target_distance
    ///
    /// # Arguments
    ///
    /// * `r_a` - Vector from body A's COM to point A
    /// * `r_b` - Vector from body B's COM to point B
    /// * `direction` - Unit vector from A to B
    pub fn distance(r_a: Vec3, r_b: Vec3, direction: Vec3) -> Self {
        Self {
            linear_a: -direction,
            angular_a: -r_a.cross(direction),
            linear_b: direction,
            angular_b: r_b.cross(direction),
        }
    }

    /// Compute Jacobian for a tangent constraint
    ///
    /// Constraint: (p_B - p_A) · normal = radius_A ± radius_B
    ///
    /// # Arguments
    ///
    /// * `r_a` - Vector from body A's COM to contact point
    /// * `r_b` - Vector from body B's COM to contact point
    /// * `normal` - Contact normal (pointing from A to B)
    pub fn tangent(r_a: Vec3, r_b: Vec3, normal: Vec3) -> Self {
        Self {
            linear_a: -normal,
            angular_a: -r_a.cross(normal),
            linear_b: normal,
            angular_b: r_b.cross(normal),
        }
    }

    /// Compute Jacobian for a concentric/coaxial constraint
    ///
    /// Constraint: axis_A and axis_B are colinear
    ///
    /// # Arguments
    ///
    /// * `r_a` - Vector from body A's COM to a point on axis A
    /// * `r_b` - Vector from body B's COM to a point on axis B
    /// * `_axis_dir` - Axis direction (for reference)
    /// * `perp_dir` - Perpendicular direction for position constraint
    pub fn concentric(r_a: Vec3, r_b: Vec3, _axis_dir: Vec3, perp_dir: Vec3) -> Self {
        Self {
            linear_a: -perp_dir,
            angular_a: -r_a.cross(perp_dir),
            linear_b: perp_dir,
            angular_b: r_b.cross(perp_dir),
        }
    }

    /// Create a zero Jacobian
    pub fn zero() -> Self {
        Self {
            linear_a: Vec3::ZERO,
            angular_a: Vec3::ZERO,
            linear_b: Vec3::ZERO,
            angular_b: Vec3::ZERO,
        }
    }

    /// Scale the Jacobian
    pub fn scale(&self, factor: f32) -> Self {
        Self {
            linear_a: self.linear_a * factor,
            angular_a: self.angular_a * factor,
            linear_b: self.linear_b * factor,
            angular_b: self.angular_b * factor,
        }
    }

    /// Negate the Jacobian
    pub fn negate(&self) -> Self {
        Self {
            linear_a: -self.linear_a,
            angular_a: -self.angular_a,
            linear_b: -self.linear_b,
            angular_b: -self.angular_b,
        }
    }

    /// Compute the dot product of two Jacobians
    pub fn dot(&self, other: &Self) -> f32 {
        self.linear_a.dot(other.linear_a)
            + self.angular_a.dot(other.angular_a)
            + self.linear_b.dot(other.linear_b)
            + self.angular_b.dot(other.angular_b)
    }

    /// Check if this Jacobian is approximately zero
    pub fn is_approx_zero(&self, tolerance: f32) -> bool {
        self.linear_a.length_squared() < tolerance
            && self.angular_a.length_squared() < tolerance
            && self.linear_b.length_squared() < tolerance
            && self.angular_b.length_squared() < tolerance
    }

    /// Compute the effective mass for this constraint (with full 3x3 inertia tensors)
    ///
    /// M_eff = J * M^-1 * J^T
    ///
    /// where M^-1 is the inverse mass matrix (including full 3x3 inertia tensors)
    pub fn compute_effective_mass(
        &self,
        inv_mass_a: f32,
        inv_inertia_a: &InertiaTensor,
        inv_mass_b: f32,
        inv_inertia_b: &InertiaTensor,
    ) -> f32 {
        // Linear term: J_v^T * m^-1 * J_v
        let linear_term_a = self.linear_a.length_squared() * inv_mass_a;
        let linear_term_b = self.linear_b.length_squared() * inv_mass_b;

        // Angular term: J_ω^T * I^-1 * J_ω (using full 3x3 inertia tensor)
        let angular_term_a = {
            let i_inv_j = inv_inertia_a.matrix * self.angular_a;
            self.angular_a.dot(i_inv_j)
        };

        let angular_term_b = {
            let i_inv_j = inv_inertia_b.matrix * self.angular_b;
            self.angular_b.dot(i_inv_j)
        };

        linear_term_a + angular_term_a + linear_term_b + angular_term_b
    }

    /// Compute the effective mass (simplified version with diagonal inertia)
    ///
    /// For backward compatibility
    #[deprecated(note = "Use compute_effective_mass with InertiaTensor instead")]
    pub fn compute_effective_mass_diagonal(
        &self,
        inv_mass_a: f32,
        inv_inertia_a: Vec3,
        inv_mass_b: f32,
        inv_inertia_b: Vec3,
    ) -> f32 {
        let linear_term_a = self.linear_a.length_squared() * inv_mass_a;
        let angular_term_a = self.angular_a.dot(inv_inertia_a * self.angular_a);

        let linear_term_b = self.linear_b.length_squared() * inv_mass_b;
        let angular_term_b = self.angular_b.dot(inv_inertia_b * self.angular_b);

        linear_term_a + angular_term_a + linear_term_b + angular_term_b
    }

    /// Apply impulse using this Jacobian
    ///
    /// Computes velocity changes: Δv = M^-1 * J^T * λ
    ///
    /// Returns (Δv_linear_a, Δω_angular_a, Δv_linear_b, Δω_angular_b)
    pub fn apply_impulse(
        &self,
        lambda: f32,
        inv_mass_a: f32,
        inv_inertia_a: &InertiaTensor,
        inv_mass_b: f32,
        inv_inertia_b: &InertiaTensor,
    ) -> (Vec3, Vec3, Vec3, Vec3) {
        // Linear impulse: Δv = m^-1 * J_v^T * λ
        let delta_v_a = self.linear_a * (inv_mass_a * lambda);
        let delta_v_b = self.linear_b * (inv_mass_b * lambda);

        // Angular impulse: Δω = I^-1 * J_ω^T * λ
        let delta_omega_a = inv_inertia_a.matrix * (self.angular_a * lambda);
        let delta_omega_b = inv_inertia_b.matrix * (self.angular_b * lambda);

        (delta_v_a, delta_omega_a, delta_v_b, delta_omega_b)
    }
}

// Trait implementations
use rcmg_linalg::jacobian_trait::JacobianMatrix;

impl JacobianMatrix for ConstraintJacobian {
    fn rows(&self) -> usize {
        1 // Single constraint equation
    }

    fn cols(&self) -> usize {
        12 // 2 bodies × 6 DOF (3 linear + 3 angular)
    }
}

/// 向后兼容的类型别名
#[deprecated(
    since = "0.2.0",
    note = "Use ConstraintJacobian instead. This type has been renamed to avoid confusion with other Jacobian types in RCMG."
)]
pub type Jacobian = ConstraintJacobian;

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_jacobian_creation() {
        let jacobian = ConstraintJacobian::new(
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0),
        );

        assert_eq!(jacobian.linear_a, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(jacobian.angular_a, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_point_to_point_jacobian() {
        let r_a = Vec3::new(1.0, 0.0, 0.0);
        let r_b = Vec3::new(-1.0, 0.0, 0.0);
        let normal = Vec3::new(0.0, 1.0, 0.0);

        let jacobian = ConstraintJacobian::point_to_point(r_a, r_b, normal);

        assert_eq!(jacobian.linear_a, Vec3::new(0.0, -1.0, 0.0));
        assert_eq!(jacobian.linear_b, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_effective_mass_computation() {
        let jacobian = ConstraintJacobian::new(
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::ZERO,
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::ZERO,
        );

        let inv_mass_a = 1.0;
        let inv_mass_b = 1.0;
        let inv_inertia_a = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
        let inv_inertia_b = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);

        let eff_mass =
            jacobian.compute_effective_mass(inv_mass_a, &inv_inertia_a, inv_mass_b, &inv_inertia_b);

        assert_relative_eq!(eff_mass, 2.0, epsilon = 1e-6);
    }

    #[test]
    fn test_effective_mass_with_full_inertia() {
        let jacobian = ConstraintJacobian::new(
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::ZERO,
            Vec3::new(-1.0, 0.0, 0.0),
        );

        let inv_inertia_a = InertiaTensor::from_diagonal(2.0, 1.0, 1.0);
        let inv_inertia_b = InertiaTensor::from_diagonal(2.0, 1.0, 1.0);

        let eff_mass = jacobian.compute_effective_mass(0.0, &inv_inertia_a, 0.0, &inv_inertia_b);

        // J_ω = (1, 0, 0), I^-1 = diag(2, 1, 1)
        // J_ω^T * I^-1 * J_ω = 1 * 2 * 1 = 2 (for each body)
        assert_relative_eq!(eff_mass, 4.0, epsilon = 1e-6);
    }

    #[test]
    fn test_apply_impulse() {
        let jacobian = ConstraintJacobian::new(
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::ZERO,
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::ZERO,
        );

        let inv_inertia_a = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);
        let inv_inertia_b = InertiaTensor::from_diagonal(1.0, 1.0, 1.0);

        let (dv_a, domega_a, dv_b, domega_b) =
            jacobian.apply_impulse(10.0, 1.0, &inv_inertia_a, 1.0, &inv_inertia_b);

        assert_eq!(dv_a, Vec3::new(10.0, 0.0, 0.0));
        assert_eq!(domega_a, Vec3::ZERO);
        assert_eq!(dv_b, Vec3::new(-10.0, 0.0, 0.0));
        assert_eq!(domega_b, Vec3::ZERO);
    }
}
