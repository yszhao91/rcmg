//! Kinematic constraints for articulated bodies
//!
//! Provides joint types commonly used in robotics and physics simulation:
//! - Hinge: 1 DOF rotation around an axis
//! - Prismatic: 1 DOF translation along an axis
//! - Ball-Socket: 3 DOF rotation (spherical joint)
//! - Fixed: 0 DOF (rigid connection)

use rcmg_core::{Quat, XYZ};

/// Type alias for f32 vectors
type Vec3 = XYZ<f32>;

/// Joint types for kinematic constraints
#[derive(Debug, Clone, PartialEq)]
pub enum JointType {
    /// Hinge joint: rotation around a single axis
    Hinge {
        /// Rotation axis (unit vector)
        axis: Vec3,
        /// Optional angle limits (min, max) in radians
        angle_limits: Option<(f32, f32)>,
    },

    /// Prismatic joint: translation along a single axis
    Prismatic {
        /// Translation axis (unit vector)
        axis: Vec3,
        /// Optional distance limits (min, max)
        distance_limits: Option<(f32, f32)>,
    },

    /// Ball-socket joint: 3 DOF rotation
    BallSocket {
        /// Optional cone angle limit (radians)
        cone_limit: Option<f32>,
    },

    /// Fixed joint: no relative motion
    Fixed,
}

/// Kinematic constraint between two bodies
#[derive(Debug, Clone)]
pub struct JointConstraint {
    /// Type of joint
    pub joint_type: JointType,

    /// Anchor point in body A's local space
    pub anchor_a: Vec3,

    /// Anchor point in body B's local space
    pub anchor_b: Vec3,

    /// Reference orientation in body A's local space
    pub ref_orientation_a: Quat,

    /// Reference orientation in body B's local space
    pub ref_orientation_b: Quat,
}

impl JointConstraint {
    /// Create a new joint constraint
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_constraints::kinematic::{JointType, JointConstraint};
    /// use rcmg_core::{XYZ, Quat};
    ///
    /// let hinge = JointConstraint::new(
    ///     JointType::Hinge {
    ///         axis: XYZ::new(0.0, 1.0, 0.0),
    ///         angle_limits: Some((-1.57, 1.57)),
    ///     },
    ///     XYZ::new(0.0, 0.0, 0.0),
    ///     XYZ::new(0.0, 0.0, 0.0),
    ///     Quat::identity(),
    ///     Quat::identity(),
    /// );
    /// ```
    pub fn new(
        joint_type: JointType,
        anchor_a: Vec3,
        anchor_b: Vec3,
        ref_orientation_a: Quat,
        ref_orientation_b: Quat,
    ) -> Self {
        Self {
            joint_type,
            anchor_a,
            anchor_b,
            ref_orientation_a,
            ref_orientation_b,
        }
    }

    /// Compute constraint violation
    ///
    /// Returns the constraint error vector (position and orientation)
    pub fn compute_violation(
        &self,
        pos_a: Vec3,
        rot_a: Quat,
        pos_b: Vec3,
        rot_b: Quat,
    ) -> ConstraintViolation {
        // Transform anchor points to world space
        let world_anchor_a = pos_a + rot_a * self.anchor_a;
        let world_anchor_b = pos_b + rot_b * self.anchor_b;

        // Position error
        let position_error = world_anchor_b - world_anchor_a;

        // Orientation error (depends on joint type)
        let orientation_error = match &self.joint_type {
            JointType::Hinge { axis, .. } => {
                // Hinge: constrain 2 axes perpendicular to hinge axis
                let world_axis_a = rot_a * *axis;
                let world_axis_b = rot_b * *axis;

                // Axis alignment error
                world_axis_b - world_axis_a
            }

            JointType::Prismatic { .. } => {
                // Prismatic: constrain all rotations
                let rel_rot = rot_b * rot_a.conjugate();
                // Use quaternion imaginary part as orientation error
                Vec3::new(rel_rot.x, rel_rot.y, rel_rot.z)
            }

            JointType::BallSocket { .. } => {
                // Ball-socket: no orientation constraint
                Vec3::ZERO
            }

            JointType::Fixed => {
                // Fixed: constrain all rotations
                let rel_rot = rot_b * rot_a.conjugate();
                // Use quaternion imaginary part as orientation error
                Vec3::new(rel_rot.x, rel_rot.y, rel_rot.z)
            }
        };

        ConstraintViolation {
            position_error,
            orientation_error,
        }
    }

    /// Get the number of degrees of freedom (DOF) constrained
    pub fn constrained_dof(&self) -> usize {
        match &self.joint_type {
            JointType::Hinge { .. } => 5,      // 3 translation + 2 rotation
            JointType::Prismatic { .. } => 5,  // 2 translation + 3 rotation
            JointType::BallSocket { .. } => 3, // 3 translation
            JointType::Fixed => 6,             // 3 translation + 3 rotation
        }
    }
}

/// Constraint violation (error vector)
#[derive(Debug, Clone, Copy)]
pub struct ConstraintViolation {
    /// Position error (3D vector)
    pub position_error: Vec3,

    /// Orientation error (3D vector, axis-angle representation)
    pub orientation_error: Vec3,
}

impl ConstraintViolation {
    /// Compute the magnitude of the violation
    pub fn magnitude(&self) -> f32 {
        self.position_error.length() + self.orientation_error.length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    const TEST_PI_LIMIT: f32 = 314.0 / 100.0;

    #[test]
    fn test_hinge_joint_creation() {
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(0.0, 1.0, 0.0),
                angle_limits: Some((-1.57, 1.57)),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(hinge.constrained_dof(), 5);
    }

    #[test]
    fn test_prismatic_joint_creation() {
        let prismatic = JointConstraint::new(
            JointType::Prismatic {
                axis: Vec3::new(1.0, 0.0, 0.0),
                distance_limits: Some((0.0, 1.0)),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(prismatic.constrained_dof(), 5);
    }

    #[test]
    fn test_ball_socket_joint_creation() {
        let ball_socket = JointConstraint::new(
            JointType::BallSocket {
                cone_limit: Some(1.0),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(ball_socket.constrained_dof(), 3);
    }

    #[test]
    fn test_fixed_joint_creation() {
        let fixed = JointConstraint::new(
            JointType::Fixed,
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(fixed.constrained_dof(), 6);
    }

    #[test]
    fn test_constraint_violation_no_error() {
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(0.0, 1.0, 0.0),
                angle_limits: None,
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        let violation =
            hinge.compute_violation(Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO, Quat::IDENTITY);

        assert_relative_eq!(violation.position_error.length(), 0.0, epsilon = 1e-6);
    }

    #[test]
    fn test_hinge_with_no_limits() {
        // 边界条件：无角度限制的铰链
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(0.0, 1.0, 0.0),
                angle_limits: None,
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(hinge.constrained_dof(), 5);
    }

    #[test]
    fn test_hinge_with_zero_limits() {
        // 边界条件：零角度限制（锁定铰链）
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(0.0, 1.0, 0.0),
                angle_limits: Some((0.0, 0.0)),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(hinge.constrained_dof(), 5);
    }

    #[test]
    fn test_prismatic_with_no_limits() {
        // 边界条件：无距离限制的滑动关节
        let prismatic = JointConstraint::new(
            JointType::Prismatic {
                axis: Vec3::new(1.0, 0.0, 0.0),
                distance_limits: None,
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(prismatic.constrained_dof(), 5);
    }

    #[test]
    fn test_ball_socket_with_no_cone_limit() {
        // 边界条件：无锥角限制的球窝关节
        let ball_socket = JointConstraint::new(
            JointType::BallSocket { cone_limit: None },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(ball_socket.constrained_dof(), 3);
    }

    #[test]
    fn test_hinge_x_axis() {
        // 测试 X 轴铰链
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(1.0, 0.0, 0.0),
                angle_limits: Some((-TEST_PI_LIMIT, TEST_PI_LIMIT)),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(hinge.constrained_dof(), 5);
    }

    #[test]
    fn test_hinge_z_axis() {
        // 测试 Z 轴铰链
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(0.0, 0.0, 1.0),
                angle_limits: Some((-1.57, 1.57)),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(hinge.constrained_dof(), 5);
    }

    #[test]
    fn test_prismatic_negative_limits() {
        // 边界条件：负距离限制
        let prismatic = JointConstraint::new(
            JointType::Prismatic {
                axis: Vec3::new(1.0, 0.0, 0.0),
                distance_limits: Some((-1.0, 1.0)),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(prismatic.constrained_dof(), 5);
    }

    #[test]
    fn test_ball_socket_zero_cone_limit() {
        // 边界条件：零锥角限制（锁定球窝关节）
        let ball_socket = JointConstraint::new(
            JointType::BallSocket {
                cone_limit: Some(0.0),
            },
            Vec3::ZERO,
            Vec3::ZERO,
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(ball_socket.constrained_dof(), 3);
    }

    #[test]
    fn test_joint_with_offset_anchors() {
        // 测试带偏移锚点的关节
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(0.0, 1.0, 0.0),
                angle_limits: None,
            },
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Quat::IDENTITY,
            Quat::IDENTITY,
        );

        assert_eq!(hinge.constrained_dof(), 5);
    }

    #[test]
    fn test_joint_with_rotated_orientation() {
        // 测试带旋转参考方向的关节
        let rotation = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), std::f32::consts::FRAC_PI_2);
        let hinge = JointConstraint::new(
            JointType::Hinge {
                axis: Vec3::new(0.0, 1.0, 0.0),
                angle_limits: None,
            },
            Vec3::ZERO,
            Vec3::ZERO,
            rotation,
            rotation,
        );

        assert_eq!(hinge.constrained_dof(), 5);
    }
}
