//! Continuous Collision Detection (CCD)
//!
//! Provides swept collision detection for fast-moving objects to prevent tunneling.

extern crate alloc;
use rcmg_core::XYZ;

/// Time of impact result
#[derive(Debug, Clone, Copy)]
pub struct TimeOfImpact {
    /// Time of impact [0, 1] where 0 = start, 1 = end
    pub toi: f32,

    /// Contact point at time of impact
    pub contact_point: XYZ<f32>,

    /// Contact normal at time of impact
    pub contact_normal: XYZ<f32>,

    /// Whether a collision was detected
    pub has_collision: bool,
}

impl TimeOfImpact {
    /// Create a no-collision result
    pub fn no_collision() -> Self {
        Self {
            toi: 1.0,
            contact_point: XYZ::new(0.0, 0.0, 0.0),
            contact_normal: XYZ::new(0.0, 1.0, 0.0),
            has_collision: false,
        }
    }

    /// Create a collision result
    pub fn collision(toi: f32, contact_point: XYZ<f32>, contact_normal: XYZ<f32>) -> Self {
        Self {
            toi,
            contact_point,
            contact_normal: contact_normal.normalize(),
            has_collision: true,
        }
    }
}

mod sphere;
pub use sphere::sphere_sphere_ccd;

/// Ray cast against sphere
///
/// # Example
///
/// ```
/// use rcmg_collision::ccd::ray_sphere_ccd;
/// use rcmg_core::XYZ;
///
/// let ray_origin = XYZ::new(-5.0, 0.0, 0.0);
/// let ray_direction = XYZ::new(1.0, 0.0, 0.0);
/// let sphere_center = XYZ::new(0.0, 0.0, 0.0);
/// let sphere_radius = 1.0;
///
/// let result = ray_sphere_ccd(ray_origin, ray_direction, sphere_center, sphere_radius);
/// assert!(result.has_collision);
/// ```
pub fn ray_sphere_ccd(
    ray_origin: XYZ<f32>,
    ray_direction: XYZ<f32>,
    sphere_center: XYZ<f32>,
    sphere_radius: f32,
) -> TimeOfImpact {
    let ray_dir = ray_direction.normalize();
    let oc = ray_origin - sphere_center;

    let a = ray_dir.length_squared();
    let b = 2.0 * oc.dot(ray_dir);
    let c = oc.length_squared() - sphere_radius * sphere_radius;

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return TimeOfImpact::no_collision();
    }

    let sqrt_disc = discriminant.sqrt();
    let t1 = (-b - sqrt_disc) / (2.0 * a);
    let t2 = (-b + sqrt_disc) / (2.0 * a);

    let toi = if t1 >= 0.0 {
        t1
    } else if t2 >= 0.0 {
        t2
    } else {
        return TimeOfImpact::no_collision();
    };

    let contact = ray_origin + ray_dir * toi;
    let normal = (contact - sphere_center).normalize();

    TimeOfImpact::collision(toi, contact, normal)
}

/// AABB swept against another AABB (conservative)
///
/// # Example
///
/// ```
/// use rcmg_collision::ccd::aabb_aabb_ccd;
/// use rcmg_core::XYZ;
///
/// let min_a = XYZ::new(0.0, 0.0, 0.0);
/// let max_a = XYZ::new(1.0, 1.0, 1.0);
/// let velocity_a = XYZ::new(5.0, 0.0, 0.0);
///
/// let min_b = XYZ::new(3.0, 0.0, 0.0);
/// let max_b = XYZ::new(4.0, 1.0, 1.0);
/// let velocity_b = XYZ::new(0.0, 0.0, 0.0);
///
/// let result = aabb_aabb_ccd(min_a, max_a, velocity_a, min_b, max_b, velocity_b);
/// assert!(result.has_collision);
/// ```
pub fn aabb_aabb_ccd(
    min_a: XYZ<f32>,
    max_a: XYZ<f32>,
    velocity_a: XYZ<f32>,
    min_b: XYZ<f32>,
    max_b: XYZ<f32>,
    velocity_b: XYZ<f32>,
) -> TimeOfImpact {
    let rel_vel = velocity_a - velocity_b;

    // Check each axis for time of first and last contact
    let mut t_first = 0.0_f32;
    let mut t_last = 1.0_f32;
    let mut contact_axis = 0;
    let mut contact_sign = 1.0;

    for axis in 0..3 {
        let vel_axis = match axis {
            0 => rel_vel.x,
            1 => rel_vel.y,
            _ => rel_vel.z,
        };

        let min_a_axis = match axis {
            0 => min_a.x,
            1 => min_a.y,
            _ => min_a.z,
        };

        let max_a_axis = match axis {
            0 => max_a.x,
            1 => max_a.y,
            _ => max_a.z,
        };

        let min_b_axis = match axis {
            0 => min_b.x,
            1 => min_b.y,
            _ => min_b.z,
        };

        let max_b_axis = match axis {
            0 => max_b.x,
            1 => max_b.y,
            _ => max_b.z,
        };

        if vel_axis.abs() < 1e-6 {
            // No relative motion on this axis
            if max_a_axis < min_b_axis || min_a_axis > max_b_axis {
                return TimeOfImpact::no_collision();
            }
        } else {
            // Compute time of first and last contact on this axis
            let t1 = (min_b_axis - max_a_axis) / vel_axis;
            let t2 = (max_b_axis - min_a_axis) / vel_axis;

            let (t_enter, t_exit) = if t1 < t2 { (t1, t2) } else { (t2, t1) };

            if t_enter > t_first {
                t_first = t_enter;
                contact_axis = axis;
                contact_sign = if vel_axis > 0.0 { -1.0 } else { 1.0 };
            }

            if t_exit < t_last {
                t_last = t_exit;
            }

            if t_first > t_last {
                return TimeOfImpact::no_collision();
            }
        }
    }

    if !(0.0..=1.0).contains(&t_first) {
        return TimeOfImpact::no_collision();
    }

    // Compute contact point and normal
    let center_a = (min_a + max_a) * 0.5 + velocity_a * t_first;
    let center_b = (min_b + max_b) * 0.5 + velocity_b * t_first;
    let contact = (center_a + center_b) * 0.5;

    let mut normal = XYZ::new(0.0, 0.0, 0.0);
    match contact_axis {
        0 => normal.x = contact_sign,
        1 => normal.y = contact_sign,
        _ => normal.z = contact_sign,
    }

    TimeOfImpact::collision(t_first, contact, normal)
}

#[cfg(test)]
mod tests;
