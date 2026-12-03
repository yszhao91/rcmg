//! Contact manifold generation for collision response
//!
//! Provides utilities for generating contact points, computing penetration depth,
//! and managing contact manifolds for physics simulation.

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// Contact point in a collision
#[derive(Debug, Clone, Copy)]
pub struct ContactPoint {
    /// Contact position in world space
    pub position: XYZ<f32>,

    /// Contact normal (from body B to body A)
    pub normal: XYZ<f32>,

    /// Penetration depth (positive = penetrating)
    pub penetration: f32,

    /// Feature ID for persistent contacts
    pub feature_id: u32,
}

impl ContactPoint {
    /// Create a new contact point
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_collision::contact_manifold::ContactPoint;
    /// use rcmg_core::XYZ;
    ///
    /// let contact = ContactPoint::new(
    ///     XYZ::new(0.0, 0.0, 0.0),
    ///     XYZ::new(0.0, 1.0, 0.0),
    ///     0.1,
    ///     0,
    /// );
    /// ```
    pub fn new(position: XYZ<f32>, normal: XYZ<f32>, penetration: f32, feature_id: u32) -> Self {
        Self {
            position,
            normal: normal.normalize(),
            penetration,
            feature_id,
        }
    }
}

/// Contact manifold between two bodies
///
/// A manifold is a collection of contact points that share similar properties
/// (e.g., same contact normal direction).
#[derive(Debug, Clone)]
pub struct ContactManifold {
    /// Contact points (up to 4 for stability)
    pub points: Vec<ContactPoint>,

    /// Average contact normal
    pub normal: XYZ<f32>,

    /// Body A identifier
    pub body_a: u32,

    /// Body B identifier
    pub body_b: u32,
}

impl ContactManifold {
    /// Create a new empty contact manifold
    ///
    /// # Example
    ///
    /// ```
    /// use rcmg_collision::contact_manifold::ContactManifold;
    /// use rcmg_core::XYZ;
    ///
    /// let manifold = ContactManifold::new(0, 1, XYZ::new(0.0, 1.0, 0.0));
    /// ```
    pub fn new(body_a: u32, body_b: u32, normal: XYZ<f32>) -> Self {
        Self {
            points: Vec::new(),
            normal: normal.normalize(),
            body_a,
            body_b,
        }
    }

    /// Add a contact point to the manifold
    ///
    /// Maintains up to 4 contact points for stability.
    /// If more than 4 points are added, the point with the smallest penetration is removed.
    pub fn add_contact(&mut self, point: ContactPoint) {
        // If we have less than 4 points, just add it
        if self.points.len() < 4 {
            self.points.push(point);
            return;
        }

        // Find the point with smallest penetration
        let mut min_idx = 0;
        let mut min_penetration = self.points[0].penetration;

        for (i, p) in self.points.iter().enumerate() {
            if p.penetration < min_penetration {
                min_penetration = p.penetration;
                min_idx = i;
            }
        }

        // Replace if new point has deeper penetration
        if point.penetration > min_penetration {
            self.points[min_idx] = point;
        }
    }

    /// Get the deepest contact point
    pub fn deepest_point(&self) -> Option<&ContactPoint> {
        self.points
            .iter()
            .max_by(|a, b| a.penetration.partial_cmp(&b.penetration).unwrap())
    }

    /// Get the average penetration depth
    pub fn average_penetration(&self) -> f32 {
        if self.points.is_empty() {
            return 0.0;
        }

        let sum: f32 = self.points.iter().map(|p| p.penetration).sum();
        sum / self.points.len() as f32
    }

    /// Check if the manifold is valid (has at least one contact point)
    pub fn is_valid(&self) -> bool {
        !self.points.is_empty()
    }

    /// Clear all contact points
    pub fn clear(&mut self) {
        self.points.clear();
    }
}

/// Sphere-sphere contact manifold generation
///
/// # Example
///
/// ```
/// use rcmg_collision::contact_manifold::sphere_sphere_manifold;
/// use rcmg_core::XYZ;
///
/// let center_a = XYZ::new(0.0, 0.0, 0.0);
/// let center_b = XYZ::new(1.5, 0.0, 0.0);
/// let radius_a = 1.0;
/// let radius_b = 1.0;
///
/// let manifold = sphere_sphere_manifold(center_a, radius_a, center_b, radius_b, 0, 1);
/// assert!(manifold.is_some());
/// ```
pub fn sphere_sphere_manifold(
    center_a: XYZ<f32>,
    radius_a: f32,
    center_b: XYZ<f32>,
    radius_b: f32,
    body_a: u32,
    body_b: u32,
) -> Option<ContactManifold> {
    let diff = center_b - center_a;
    let distance = diff.length();

    // Check if spheres are colliding
    let sum_radii = radius_a + radius_b;
    if distance >= sum_radii {
        return None;
    }

    // Compute contact normal (from B to A)
    let normal = if distance > 1e-6 {
        -diff / distance
    } else {
        // Spheres are at same position, use arbitrary normal
        XYZ::new(0.0, 1.0, 0.0)
    };

    // Compute penetration depth
    let penetration = sum_radii - distance;

    // Compute contact position (on surface of sphere A)
    let position = center_a - normal * radius_a;

    let mut manifold = ContactManifold::new(body_a, body_b, normal);
    manifold.add_contact(ContactPoint::new(position, normal, penetration, 0));

    Some(manifold)
}

/// Box-box contact manifold generation (simplified)
///
/// This is a simplified version that only handles axis-aligned boxes.
/// For oriented boxes, use SAT (Separating Axis Theorem).
pub fn aabb_aabb_manifold(
    min_a: XYZ<f32>,
    max_a: XYZ<f32>,
    min_b: XYZ<f32>,
    max_b: XYZ<f32>,
    body_a: u32,
    body_b: u32,
) -> Option<ContactManifold> {
    // Check for overlap on each axis
    let overlap_x = (max_a.x.min(max_b.x) - min_a.x.max(min_b.x)).max(0.0);
    let overlap_y = (max_a.y.min(max_b.y) - min_a.y.max(min_b.y)).max(0.0);
    let overlap_z = (max_a.z.min(max_b.z) - min_a.z.max(min_b.z)).max(0.0);

    // No collision if any axis has no overlap
    if overlap_x == 0.0 || overlap_y == 0.0 || overlap_z == 0.0 {
        return None;
    }

    // Find the axis with minimum overlap (separation axis)
    let (normal, penetration) = if overlap_x < overlap_y && overlap_x < overlap_z {
        let dir = if (min_a.x + max_a.x) < (min_b.x + max_b.x) {
            XYZ::new(-1.0, 0.0, 0.0)
        } else {
            XYZ::new(1.0, 0.0, 0.0)
        };
        (dir, overlap_x)
    } else if overlap_y < overlap_z {
        let dir = if (min_a.y + max_a.y) < (min_b.y + max_b.y) {
            XYZ::new(0.0, -1.0, 0.0)
        } else {
            XYZ::new(0.0, 1.0, 0.0)
        };
        (dir, overlap_y)
    } else {
        let dir = if (min_a.z + max_a.z) < (min_b.z + max_b.z) {
            XYZ::new(0.0, 0.0, -1.0)
        } else {
            XYZ::new(0.0, 0.0, 1.0)
        };
        (dir, overlap_z)
    };

    // Compute contact position (center of overlap region)
    let contact_min = XYZ::new(
        min_a.x.max(min_b.x),
        min_a.y.max(min_b.y),
        min_a.z.max(min_b.z),
    );
    let contact_max = XYZ::new(
        max_a.x.min(max_b.x),
        max_a.y.min(max_b.y),
        max_a.z.min(max_b.z),
    );
    let position = (contact_min + contact_max) * 0.5;

    let mut manifold = ContactManifold::new(body_a, body_b, normal);
    manifold.add_contact(ContactPoint::new(position, normal, penetration, 0));

    Some(manifold)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contact_point_creation() {
        let point = ContactPoint::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 2.0, 0.0), 0.1, 0);

        assert_eq!(point.position, XYZ::new(0.0, 0.0, 0.0));
        assert_eq!(point.normal, XYZ::new(0.0, 1.0, 0.0)); // normalized
        assert_eq!(point.penetration, 0.1);
    }

    #[test]
    fn test_manifold_creation() {
        let manifold = ContactManifold::new(0, 1, XYZ::new(0.0, 1.0, 0.0));

        assert_eq!(manifold.body_a, 0);
        assert_eq!(manifold.body_b, 1);
        assert_eq!(manifold.normal, XYZ::new(0.0, 1.0, 0.0));
        assert!(!manifold.is_valid());
    }

    #[test]
    fn test_manifold_add_contact() {
        let mut manifold = ContactManifold::new(0, 1, XYZ::new(0.0, 1.0, 0.0));

        let point = ContactPoint::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 1.0, 0.0), 0.1, 0);

        manifold.add_contact(point);
        assert!(manifold.is_valid());
        assert_eq!(manifold.points.len(), 1);
    }

    #[test]
    fn test_manifold_max_4_points() {
        let mut manifold = ContactManifold::new(0, 1, XYZ::new(0.0, 1.0, 0.0));

        // Add 5 points
        for i in 0..5 {
            let point = ContactPoint::new(
                XYZ::new(i as f32, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
                0.1 + i as f32 * 0.01,
                i as u32,
            );
            manifold.add_contact(point);
        }

        // Should only keep 4 points
        assert_eq!(manifold.points.len(), 4);
    }

    #[test]
    fn test_sphere_sphere_collision() {
        let center_a = XYZ::new(0.0, 0.0, 0.0);
        let center_b = XYZ::new(1.5, 0.0, 0.0);
        let radius_a = 1.0;
        let radius_b = 1.0;

        let manifold = sphere_sphere_manifold(center_a, radius_a, center_b, radius_b, 0, 1);

        assert!(manifold.is_some());
        let manifold = manifold.unwrap();
        assert_eq!(manifold.points.len(), 1);
        assert!((manifold.points[0].penetration - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_sphere_sphere_no_collision() {
        let center_a = XYZ::new(0.0, 0.0, 0.0);
        let center_b = XYZ::new(3.0, 0.0, 0.0);
        let radius_a = 1.0;
        let radius_b = 1.0;

        let manifold = sphere_sphere_manifold(center_a, radius_a, center_b, radius_b, 0, 1);

        assert!(manifold.is_none());
    }

    #[test]
    fn test_aabb_aabb_collision() {
        let min_a = XYZ::new(0.0, 0.0, 0.0);
        let max_a = XYZ::new(2.0, 2.0, 2.0);
        let min_b = XYZ::new(1.0, 1.0, 1.0);
        let max_b = XYZ::new(3.0, 3.0, 3.0);

        let manifold = aabb_aabb_manifold(min_a, max_a, min_b, max_b, 0, 1);

        assert!(manifold.is_some());
        let manifold = manifold.unwrap();
        assert_eq!(manifold.points.len(), 1);
        assert!(manifold.points[0].penetration > 0.0);
    }

    #[test]
    fn test_aabb_aabb_no_collision() {
        let min_a = XYZ::new(0.0, 0.0, 0.0);
        let max_a = XYZ::new(1.0, 1.0, 1.0);
        let min_b = XYZ::new(2.0, 2.0, 2.0);
        let max_b = XYZ::new(3.0, 3.0, 3.0);

        let manifold = aabb_aabb_manifold(min_a, max_a, min_b, max_b, 0, 1);

        assert!(manifold.is_none());
    }

    #[test]
    fn test_deepest_point() {
        let mut manifold = ContactManifold::new(0, 1, XYZ::new(0.0, 1.0, 0.0));

        manifold.add_contact(ContactPoint::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            0.1,
            0,
        ));

        manifold.add_contact(ContactPoint::new(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            0.3,
            1,
        ));

        let deepest = manifold.deepest_point().unwrap();
        assert_eq!(deepest.penetration, 0.3);
    }

    #[test]
    fn test_average_penetration() {
        let mut manifold = ContactManifold::new(0, 1, XYZ::new(0.0, 1.0, 0.0));

        manifold.add_contact(ContactPoint::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            0.1,
            0,
        ));

        manifold.add_contact(ContactPoint::new(
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            0.3,
            1,
        ));

        assert!((manifold.average_penetration() - 0.2).abs() < 1e-6);
    }
}
