//! Jacobian matrix computation for constraint systems
//!
//! Provides utilities for computing Jacobian matrices used in:
//! - Constraint-based physics simulation
//! - Inverse kinematics
//! - Optimization problems

use rcmg_core::{Mat3, XYZ};

/// Jacobian matrix for a 3D constraint
///
/// Represents the partial derivatives of constraint functions with respect to
/// position and orientation variables.
#[derive(Debug, Clone)]
pub struct Jacobian3 {
    /// Linear velocity Jacobian (3x3)
    pub linear: Mat3<f32>,
    /// Angular velocity Jacobian (3x3)
    pub angular: Mat3<f32>,
}

impl Jacobian3 {
    /// Create a new Jacobian matrix
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_linalg::jacobian::Jacobian3;
    /// use rcmg_core::Mat3;
    ///
    /// let j = Jacobian3::new(Mat3::identity(), Mat3::identity());
    /// ```
    pub fn new(linear: Mat3<f32>, angular: Mat3<f32>) -> Self {
        Self { linear, angular }
    }

    /// Create a zero Jacobian
    pub fn zero() -> Self {
        Self {
            linear: Mat3::zero(),
            angular: Mat3::zero(),
        }
    }

    /// Create an identity Jacobian
    pub fn identity() -> Self {
        Self {
            linear: Mat3::identity(),
            angular: Mat3::identity(),
        }
    }

    /// Compute Jacobian for a point constraint
    ///
    /// Given a point `p` attached to a body at position `r`, compute the Jacobian
    /// that relates body velocity to point velocity.
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_linalg::jacobian::Jacobian3;
    /// use rcmg_core::XYZ;
    ///
    /// let r = XYZ::new(1.0, 0.0, 0.0);
    /// let j = Jacobian3::point_constraint(r);
    /// ```
    pub fn point_constraint(r: XYZ<f32>) -> Self {
        // Linear part: identity (point moves with body)
        let linear = Mat3::identity();

        // Angular part: -[r]× (cross product matrix)
        // This relates angular velocity ω to linear velocity v = ω × r
        let angular = Mat3::from_cols(
            XYZ::new(0.0, r.z, -r.y),
            XYZ::new(-r.z, 0.0, r.x),
            XYZ::new(r.y, -r.x, 0.0),
        );

        Self { linear, angular }
    }

    /// Compute Jacobian for a distance constraint
    ///
    /// Given two points separated by vector `d`, compute the Jacobian for
    /// maintaining a fixed distance.
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_linalg::jacobian::Jacobian3;
    /// use rcmg_core::XYZ;
    ///
    /// let d = XYZ::new(1.0, 0.0, 0.0);
    /// let j = Jacobian3::distance_constraint(d);
    /// ```
    pub fn distance_constraint(d: XYZ<f32>) -> Self {
        let len = d.length();
        if len < 1e-6 {
            return Self::zero();
        }

        let n = d / len;

        // Linear part: constraint gradient is along the direction vector
        let linear = Mat3::from_cols(
            XYZ::new(n.x, 0.0, 0.0),
            XYZ::new(n.y, 0.0, 0.0),
            XYZ::new(n.z, 0.0, 0.0),
        );

        Self {
            linear,
            angular: Mat3::zero(),
        }
    }

    /// Compute Jacobian for a hinge joint constraint
    ///
    /// Given a hinge axis `axis`, compute the Jacobian that constrains
    /// rotation to be around that axis only.
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_linalg::jacobian::Jacobian3;
    /// use rcmg_core::XYZ;
    ///
    /// let axis = XYZ::new(0.0, 1.0, 0.0);
    /// let j = Jacobian3::hinge_constraint(axis);
    /// ```
    pub fn hinge_constraint(axis: XYZ<f32>) -> Self {
        let axis = axis.normalize();

        // Linear part: zero (hinge doesn't constrain translation)
        let linear = Mat3::zero();

        // Angular part: two perpendicular vectors to the axis
        // These form the constraint space (rotations NOT allowed)
        let (perp1, perp2) = perpendicular_basis(axis);

        let angular = Mat3::from_cols(perp1, perp2, XYZ::new(0.0, 0.0, 0.0));

        Self { linear, angular }
    }

    /// Transpose the Jacobian
    pub fn transpose(&self) -> Self {
        Self {
            linear: self.linear.transpose(),
            angular: self.angular.transpose(),
        }
    }

    /// Multiply Jacobian by a 3D vector
    ///
    /// Computes J * v where v is a velocity vector
    pub fn mul_vec(&self, linear_vel: XYZ<f32>, angular_vel: XYZ<f32>) -> XYZ<f32> {
        self.linear * linear_vel + self.angular * angular_vel
    }
}

/// Compute two perpendicular unit vectors to a given vector
fn perpendicular_basis(v: XYZ<f32>) -> (XYZ<f32>, XYZ<f32>) {
    let v = v.normalize();

    // Find a vector not parallel to v
    let candidate = if v.x.abs() < 0.9 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };

    // First perpendicular vector
    let perp1 = v.cross(candidate).normalize();

    // Second perpendicular vector
    let perp2 = v.cross(perp1).normalize();

    (perp1, perp2)
}

/// Jacobian matrix for a 6-DOF constraint (position + orientation)
///
/// Used for full rigid body constraints in 3D space.
#[derive(Debug, Clone)]
pub struct Jacobian6 {
    /// Position Jacobian (3x6)
    pub position: [XYZ<f32>; 6],
    /// Orientation Jacobian (3x6)
    pub orientation: [XYZ<f32>; 6],
}

impl Jacobian6 {
    /// Create a new 6-DOF Jacobian
    pub fn new(position: [XYZ<f32>; 6], orientation: [XYZ<f32>; 6]) -> Self {
        Self {
            position,
            orientation,
        }
    }

    /// Create a zero Jacobian
    pub fn zero() -> Self {
        Self {
            position: [XYZ::new(0.0, 0.0, 0.0); 6],
            orientation: [XYZ::new(0.0, 0.0, 0.0); 6],
        }
    }

    /// Compute Jacobian for a fixed joint (all DOFs constrained)
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_linalg::jacobian::Jacobian6;
    /// use rcmg_core::XYZ;
    ///
    /// let anchor = XYZ::new(0.0, 0.0, 0.0);
    /// let j = Jacobian6::fixed_joint(anchor);
    /// ```
    pub fn fixed_joint(_anchor: XYZ<f32>) -> Self {
        // Position constraints: 3 DOFs (x, y, z)
        let mut position = [XYZ::new(0.0, 0.0, 0.0); 6];
        position[0] = XYZ::new(1.0, 0.0, 0.0);
        position[1] = XYZ::new(0.0, 1.0, 0.0);
        position[2] = XYZ::new(0.0, 0.0, 1.0);

        // Orientation constraints: 3 DOFs (rotation around x, y, z)
        let mut orientation = [XYZ::new(0.0, 0.0, 0.0); 6];
        orientation[3] = XYZ::new(1.0, 0.0, 0.0);
        orientation[4] = XYZ::new(0.0, 1.0, 0.0);
        orientation[5] = XYZ::new(0.0, 0.0, 1.0);

        Self {
            position,
            orientation,
        }
    }

    /// Compute Jacobian for a ball-socket joint (position constrained, rotation free)
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_linalg::jacobian::Jacobian6;
    /// use rcmg_core::XYZ;
    ///
    /// let anchor = XYZ::new(0.0, 0.0, 0.0);
    /// let j = Jacobian6::ball_socket_joint(anchor);
    /// ```
    pub fn ball_socket_joint(_anchor: XYZ<f32>) -> Self {
        // Position constraints: 3 DOFs
        let mut position = [XYZ::new(0.0, 0.0, 0.0); 6];
        position[0] = XYZ::new(1.0, 0.0, 0.0);
        position[1] = XYZ::new(0.0, 1.0, 0.0);
        position[2] = XYZ::new(0.0, 0.0, 1.0);

        // No orientation constraints (free rotation)
        let orientation = [XYZ::new(0.0, 0.0, 0.0); 6];

        Self {
            position,
            orientation,
        }
    }
}

// Trait implementations
use crate::jacobian_trait::JacobianMatrix;

impl JacobianMatrix for Jacobian3 {
    fn rows(&self) -> usize {
        6 // 3 for linear + 3 for angular
    }

    fn cols(&self) -> usize {
        3
    }
}

impl JacobianMatrix for Jacobian6 {
    fn rows(&self) -> usize {
        6 // 3 for position + 3 for orientation
    }

    fn cols(&self) -> usize {
        6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jacobian3_creation() {
        let j = Jacobian3::zero();
        assert_eq!(j.linear, Mat3::zero());
        assert_eq!(j.angular, Mat3::zero());

        let j = Jacobian3::identity();
        assert_eq!(j.linear, Mat3::identity());
        assert_eq!(j.angular, Mat3::identity());
    }

    #[test]
    fn test_point_constraint() {
        let r = XYZ::new(1.0, 0.0, 0.0);
        let j = Jacobian3::point_constraint(r);

        // Linear part should be identity
        assert_eq!(j.linear, Mat3::identity());

        // Angular part should be -[r]×
        let expected_angular = Mat3::from_cols(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(0.0, -1.0, 0.0),
        );
        assert_eq!(j.angular, expected_angular);
    }

    #[test]
    fn test_distance_constraint() {
        let d = XYZ::new(2.0, 0.0, 0.0);
        let j = Jacobian3::distance_constraint(d);

        // Should have normalized direction in linear part
        let n = d.normalize();
        assert!((j.linear.x_axis.x - n.x).abs() < 1e-6);
    }

    #[test]
    fn test_hinge_constraint() {
        let axis = XYZ::new(0.0, 1.0, 0.0);
        let j = Jacobian3::hinge_constraint(axis);

        // Linear part should be zero
        assert_eq!(j.linear, Mat3::zero());

        // Angular part should have two perpendicular vectors to axis
        let perp1 = j.angular.x_axis;
        let perp2 = j.angular.y_axis;

        // Check perpendicularity
        assert!(perp1.dot(axis).abs() < 1e-6);
        assert!(perp2.dot(axis).abs() < 1e-6);
        assert!(perp1.dot(perp2).abs() < 1e-6);
    }

    #[test]
    fn test_jacobian6_fixed_joint() {
        let anchor = XYZ::new(0.0, 0.0, 0.0);
        let j = Jacobian6::fixed_joint(anchor);

        // Should constrain all 6 DOFs
        assert_eq!(j.position[0], XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(j.position[1], XYZ::new(0.0, 1.0, 0.0));
        assert_eq!(j.position[2], XYZ::new(0.0, 0.0, 1.0));
        assert_eq!(j.orientation[3], XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(j.orientation[4], XYZ::new(0.0, 1.0, 0.0));
        assert_eq!(j.orientation[5], XYZ::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_jacobian6_ball_socket() {
        let anchor = XYZ::new(0.0, 0.0, 0.0);
        let j = Jacobian6::ball_socket_joint(anchor);

        // Should constrain position only
        assert_eq!(j.position[0], XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(j.position[1], XYZ::new(0.0, 1.0, 0.0));
        assert_eq!(j.position[2], XYZ::new(0.0, 0.0, 1.0));

        // Orientation should be free
        for i in 0..6 {
            assert_eq!(j.orientation[i], XYZ::new(0.0, 0.0, 0.0));
        }
    }

    #[test]
    fn test_perpendicular_basis() {
        let v = XYZ::new(0.0, 1.0, 0.0);
        let (perp1, perp2) = perpendicular_basis(v);

        // Check perpendicularity
        assert!(perp1.dot(v).abs() < 1e-6);
        assert!(perp2.dot(v).abs() < 1e-6);
        assert!(perp1.dot(perp2).abs() < 1e-6);

        // Check normalization
        assert!((perp1.length() - 1.0).abs() < 1e-6);
        assert!((perp2.length() - 1.0).abs() < 1e-6);
    }

    // ========== 边界条件测试 ==========

    #[test]
    fn test_jacobian3_zero() {
        let j = Jacobian3::zero();
        assert_eq!(j.linear, Mat3::zero());
        assert_eq!(j.angular, Mat3::zero());
    }

    #[test]
    fn test_jacobian3_identity() {
        let j = Jacobian3::identity();
        assert_eq!(j.linear, Mat3::identity());
        assert_eq!(j.angular, Mat3::identity());
    }

    #[test]
    fn test_jacobian6_zero_position() {
        let j = Jacobian6::new([XYZ::new(0.0, 0.0, 0.0); 6], [XYZ::new(0.0, 0.0, 0.0); 6]);

        for i in 0..6 {
            assert_eq!(j.position[i], XYZ::new(0.0, 0.0, 0.0));
            assert_eq!(j.orientation[i], XYZ::new(0.0, 0.0, 0.0));
        }
    }

    #[test]
    fn test_perpendicular_basis_x_axis() {
        let v = XYZ::new(1.0, 0.0, 0.0);
        let (perp1, perp2) = perpendicular_basis(v);

        assert!(perp1.dot(v).abs() < 1e-6);
        assert!(perp2.dot(v).abs() < 1e-6);
        assert!(perp1.dot(perp2).abs() < 1e-6);
        assert!((perp1.length() - 1.0).abs() < 1e-6);
        assert!((perp2.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_perpendicular_basis_z_axis() {
        let v = XYZ::new(0.0, 0.0, 1.0);
        let (perp1, perp2) = perpendicular_basis(v);

        assert!(perp1.dot(v).abs() < 1e-6);
        assert!(perp2.dot(v).abs() < 1e-6);
        assert!(perp1.dot(perp2).abs() < 1e-6);
        assert!((perp1.length() - 1.0).abs() < 1e-6);
        assert!((perp2.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_perpendicular_basis_arbitrary() {
        let v = XYZ::new(1.0, 2.0, 3.0).normalize();
        let (perp1, perp2) = perpendicular_basis(v);

        assert!(perp1.dot(v).abs() < 1e-6);
        assert!(perp2.dot(v).abs() < 1e-6);
        assert!(perp1.dot(perp2).abs() < 1e-6);
        assert!((perp1.length() - 1.0).abs() < 1e-6);
        assert!((perp2.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_point_constraint_zero_position() {
        let r = XYZ::new(0.0, 0.0, 0.0);
        let j = Jacobian3::point_constraint(r);
        assert_eq!(j.linear, Mat3::identity());
        assert_eq!(j.angular, Mat3::zero());
    }

    #[test]
    fn test_distance_constraint_zero_distance() {
        let d = XYZ::new(0.0, 0.0, 0.0);
        let j = Jacobian3::distance_constraint(d);
        // Zero distance should produce zero or identity Jacobian
        assert!(j.linear.x_axis.length().is_finite());
    }

    #[test]
    fn test_jacobian6_fixed_joint_non_origin() {
        let anchor = XYZ::new(1.0, 2.0, 3.0);
        let j = Jacobian6::fixed_joint(anchor);
        // Should still constrain all 6 DOFs regardless of anchor position
        assert_eq!(j.position[0], XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(j.position[1], XYZ::new(0.0, 1.0, 0.0));
        assert_eq!(j.position[2], XYZ::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_jacobian6_ball_socket_non_origin() {
        let anchor = XYZ::new(5.0, -2.0, 1.0);
        let j = Jacobian6::ball_socket_joint(anchor);
        // Should constrain position regardless of anchor
        assert_eq!(j.position[0], XYZ::new(1.0, 0.0, 0.0));
        assert_eq!(j.position[1], XYZ::new(0.0, 1.0, 0.0));
        assert_eq!(j.position[2], XYZ::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_point_constraint_large_position() {
        let r = XYZ::new(1000.0, 2000.0, 3000.0);
        let j = Jacobian3::point_constraint(r);
        assert_eq!(j.linear, Mat3::identity());
        // Angular part should be finite
        assert!(j.angular.x_axis.length().is_finite());
        assert!(j.angular.y_axis.length().is_finite());
        assert!(j.angular.z_axis.length().is_finite());
    }
}
