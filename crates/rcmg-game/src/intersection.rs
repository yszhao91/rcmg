//! 高级相交测试模块
//!
//! 提供射线与各种几何体的相交测试

mod closest;
mod rays;
mod torus;

pub use closest::segment_segment_closest_points;
pub use rays::{
    ray_capsule_intersection, ray_cone_intersection, ray_cylinder_intersection,
    ray_ellipsoid_intersection, ray_triangle_intersection,
};
pub use torus::ray_torus_intersection;
pub use torus::ray_torus_intersection as try_ray_torus_intersection;

#[cfg(test)]
mod tests;
