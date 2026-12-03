//! Geometric constraints for CAD assembly
//!
//! Provides constraints commonly used in parametric CAD modeling.

use rcmg_core::XYZ;

/// Type alias for f32 vectors
type Vec3 = XYZ<f32>;

/// Geometric constraint types
#[derive(Debug, Clone, PartialEq)]
pub enum GeometricConstraint {
    /// Point must lie on a plane
    PointOnPlane {
        /// The point to constrain
        point: Vec3,
        /// Origin of the plane
        plane_origin: Vec3,
        /// Normal vector of the plane
        plane_normal: Vec3,
    },

    /// Point must lie on a line
    PointOnLine {
        /// The point to constrain
        point: Vec3,
        /// Origin of the line
        line_origin: Vec3,
        /// Direction vector of the line
        line_direction: Vec3,
    },

    /// Distance between two points must be fixed
    Distance {
        /// First point
        point1: Vec3,
        /// Second point
        point2: Vec3,
        /// Target distance
        distance: f32,
    },

    /// Two vectors must be parallel
    Parallel {
        /// First vector
        vector1: Vec3,
        /// Second vector
        vector2: Vec3,
    },

    /// Two vectors must be perpendicular
    Perpendicular {
        /// First vector
        vector1: Vec3,
        /// Second vector
        vector2: Vec3,
    },

    /// Angle between two vectors must be fixed
    Angle {
        /// First vector
        vector1: Vec3,
        /// Second vector
        vector2: Vec3,
        /// Target angle in radians
        angle: f32,
    },

    /// Two surfaces must be tangent
    Tangent {
        /// First contact point
        point1: Vec3,
        /// Second contact point
        point2: Vec3,
        /// Contact normal (pointing from surface 1 to surface 2)
        normal: Vec3,
        /// Radius of first surface (0.0 for plane)
        radius1: f32,
        /// Radius of second surface (0.0 for plane)
        radius2: f32,
    },

    /// Two circular features must be concentric/coaxial
    Concentric {
        /// Center of first circle
        center1: Vec3,
        /// Center of second circle
        center2: Vec3,
        /// Axis direction
        axis_direction: Vec3,
    },

    /// Two points/planes must be coincident
    Coincident {
        /// First point
        point1: Vec3,
        /// Second point
        point2: Vec3,
        /// Optional normal (for planar coincident)
        normal: Option<Vec3>,
    },

    /// Two entities must be symmetric about a plane
    Symmetric {
        /// First point
        point1: Vec3,
        /// Second point
        point2: Vec3,
        /// Symmetry plane origin
        plane_origin: Vec3,
        /// Symmetry plane normal
        plane_normal: Vec3,
    },

    /// Two bodies must be locked together (no relative motion)
    Lock,
}

impl GeometricConstraint {
    /// Compute constraint violation
    ///
    /// Returns the magnitude of constraint violation (0 = satisfied)
    pub fn compute_violation(&self) -> f32 {
        match self {
            GeometricConstraint::PointOnPlane {
                point,
                plane_origin,
                plane_normal,
            } => {
                let plane_normal = plane_normal.normalize();
                let to_point = *point - *plane_origin;
                to_point.dot(plane_normal).abs()
            }

            GeometricConstraint::PointOnLine {
                point,
                line_origin,
                line_direction,
            } => {
                let line_direction = line_direction.normalize();
                let to_point = *point - *line_origin;
                let projection = to_point.dot(line_direction) * line_direction;
                let perpendicular = to_point - projection;
                perpendicular.length()
            }

            GeometricConstraint::Distance {
                point1,
                point2,
                distance,
            } => {
                let actual_distance = (*point2 - *point1).length();
                (actual_distance - distance).abs()
            }

            GeometricConstraint::Parallel { vector1, vector2 } => {
                let v1 = vector1.normalize();
                let v2 = vector2.normalize();
                v1.cross(v2).length()
            }

            GeometricConstraint::Perpendicular { vector1, vector2 } => {
                let v1 = vector1.normalize();
                let v2 = vector2.normalize();
                v1.dot(v2).abs()
            }

            GeometricConstraint::Angle {
                vector1,
                vector2,
                angle,
            } => {
                let v1 = vector1.normalize();
                let v2 = vector2.normalize();
                let cos_angle = v1.dot(v2).clamp(-1.0, 1.0);
                let actual_angle = cos_angle.acos();
                (actual_angle - angle).abs()
            }

            GeometricConstraint::Tangent {
                point1,
                point2,
                normal,
                radius1,
                radius2,
            } => {
                let normal = normal.normalize();
                let distance = (*point2 - *point1).dot(normal);
                let expected_distance = radius1 + radius2;
                (distance - expected_distance).abs()
            }

            GeometricConstraint::Concentric {
                center1,
                center2,
                axis_direction,
            } => {
                let axis = axis_direction.normalize();
                let delta = *center2 - *center1;
                let projection = delta.dot(axis) * axis;
                let perpendicular = delta - projection;
                perpendicular.length()
            }

            GeometricConstraint::Coincident {
                point1,
                point2,
                normal,
            } => {
                if let Some(n) = normal {
                    let n = n.normalize();
                    let delta = *point2 - *point1;
                    delta.dot(n).abs()
                } else {
                    (*point2 - *point1).length()
                }
            }

            GeometricConstraint::Symmetric {
                point1,
                point2,
                plane_origin,
                plane_normal,
            } => {
                let normal = plane_normal.normalize();
                let midpoint = (*point1 + *point2) * 0.5;
                let to_mid = midpoint - *plane_origin;
                let distance = to_mid.dot(normal).abs();
                let line_vec = *point2 - *point1;
                let parallel_to_normal = (line_vec.dot(normal).abs() - line_vec.length()).abs();
                distance + parallel_to_normal * 0.1
            }

            GeometricConstraint::Lock => 0.0,
        }
    }

    /// Check if constraint is satisfied (within tolerance)
    pub fn is_satisfied(&self, tolerance: f32) -> bool {
        self.compute_violation() < tolerance
    }

    /// Get the constraint type name for debugging
    pub fn type_name(&self) -> &'static str {
        match self {
            GeometricConstraint::PointOnPlane { .. } => "PointOnPlane",
            GeometricConstraint::PointOnLine { .. } => "PointOnLine",
            GeometricConstraint::Distance { .. } => "Distance",
            GeometricConstraint::Parallel { .. } => "Parallel",
            GeometricConstraint::Perpendicular { .. } => "Perpendicular",
            GeometricConstraint::Angle { .. } => "Angle",
            GeometricConstraint::Tangent { .. } => "Tangent",
            GeometricConstraint::Concentric { .. } => "Concentric",
            GeometricConstraint::Coincident { .. } => "Coincident",
            GeometricConstraint::Symmetric { .. } => "Symmetric",
            GeometricConstraint::Lock => "Lock",
        }
    }

    /// Create a PointOnPlane constraint
    pub fn point_on_plane(point: Vec3, plane_origin: Vec3, plane_normal: Vec3) -> Self {
        GeometricConstraint::PointOnPlane {
            point,
            plane_origin,
            plane_normal,
        }
    }

    /// Create a PointOnLine constraint
    pub fn point_on_line(point: Vec3, line_origin: Vec3, line_direction: Vec3) -> Self {
        GeometricConstraint::PointOnLine {
            point,
            line_origin,
            line_direction,
        }
    }

    /// Create a Distance constraint
    pub fn distance(point1: Vec3, point2: Vec3, distance: f32) -> Self {
        GeometricConstraint::Distance {
            point1,
            point2,
            distance,
        }
    }

    /// Create a Parallel constraint
    pub fn parallel(vector1: Vec3, vector2: Vec3) -> Self {
        GeometricConstraint::Parallel { vector1, vector2 }
    }

    /// Create a Perpendicular constraint
    pub fn perpendicular(vector1: Vec3, vector2: Vec3) -> Self {
        GeometricConstraint::Perpendicular { vector1, vector2 }
    }

    /// Create an Angle constraint
    pub fn angle(vector1: Vec3, vector2: Vec3, angle: f32) -> Self {
        GeometricConstraint::Angle {
            vector1,
            vector2,
            angle,
        }
    }

    /// Create a Tangent constraint
    pub fn tangent(point1: Vec3, point2: Vec3, normal: Vec3, radius1: f32, radius2: f32) -> Self {
        GeometricConstraint::Tangent {
            point1,
            point2,
            normal,
            radius1,
            radius2,
        }
    }

    /// Create a Concentric constraint
    pub fn concentric(center1: Vec3, center2: Vec3, axis_direction: Vec3) -> Self {
        GeometricConstraint::Concentric {
            center1,
            center2,
            axis_direction,
        }
    }

    /// Create a Coincident constraint
    pub fn coincident(point1: Vec3, point2: Vec3) -> Self {
        GeometricConstraint::Coincident {
            point1,
            point2,
            normal: None,
        }
    }

    /// Create a planar Coincident constraint
    pub fn coincident_planar(point1: Vec3, point2: Vec3, normal: Vec3) -> Self {
        GeometricConstraint::Coincident {
            point1,
            point2,
            normal: Some(normal),
        }
    }

    /// Create a Symmetric constraint
    pub fn symmetric(point1: Vec3, point2: Vec3, plane_origin: Vec3, plane_normal: Vec3) -> Self {
        GeometricConstraint::Symmetric {
            point1,
            point2,
            plane_origin,
            plane_normal,
        }
    }

    /// Create a Lock constraint
    pub fn lock() -> Self {
        GeometricConstraint::Lock
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_point_on_plane_satisfied() {
        let constraint = GeometricConstraint::PointOnPlane {
            point: Vec3::new(1.0, 0.0, 0.0),
            plane_origin: Vec3::ZERO,
            plane_normal: Vec3::new(0.0, 1.0, 0.0),
        };

        assert_relative_eq!(constraint.compute_violation(), 0.0, epsilon = 1e-6);
        assert!(constraint.is_satisfied(1e-6));
    }

    #[test]
    fn test_point_on_plane_violated() {
        let constraint = GeometricConstraint::PointOnPlane {
            point: Vec3::new(1.0, 2.0, 0.0),
            plane_origin: Vec3::ZERO,
            plane_normal: Vec3::new(0.0, 1.0, 0.0),
        };

        assert_relative_eq!(constraint.compute_violation(), 2.0, epsilon = 1e-6);
        assert!(!constraint.is_satisfied(1e-6));
    }

    #[test]
    fn test_distance_constraint_satisfied() {
        let constraint = GeometricConstraint::Distance {
            point1: Vec3::ZERO,
            point2: Vec3::new(3.0, 4.0, 0.0),
            distance: 5.0,
        };

        assert_relative_eq!(constraint.compute_violation(), 0.0, epsilon = 1e-6);
        assert!(constraint.is_satisfied(1e-6));
    }

    #[test]
    fn test_parallel_constraint_satisfied() {
        let constraint = GeometricConstraint::Parallel {
            vector1: Vec3::new(1.0, 0.0, 0.0),
            vector2: Vec3::new(2.0, 0.0, 0.0),
        };

        assert_relative_eq!(constraint.compute_violation(), 0.0, epsilon = 1e-6);
        assert!(constraint.is_satisfied(1e-6));
    }

    #[test]
    fn test_perpendicular_constraint_satisfied() {
        let constraint = GeometricConstraint::Perpendicular {
            vector1: Vec3::new(1.0, 0.0, 0.0),
            vector2: Vec3::new(0.0, 1.0, 0.0),
        };

        assert_relative_eq!(constraint.compute_violation(), 0.0, epsilon = 1e-6);
        assert!(constraint.is_satisfied(1e-6));
    }

    #[test]
    fn test_angle_constraint_satisfied() {
        let constraint = GeometricConstraint::Angle {
            vector1: Vec3::new(1.0, 0.0, 0.0),
            vector2: Vec3::new(1.0, 1.0, 0.0),
            angle: std::f32::consts::FRAC_PI_4, // 45 degrees
        };

        assert_relative_eq!(constraint.compute_violation(), 0.0, epsilon = 1e-6);
        assert!(constraint.is_satisfied(1e-6));
    }
}
