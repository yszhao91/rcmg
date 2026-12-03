//! 经输入校验的 f64 射线相交基础算法；不依赖场景、BVH 或渲染后端。
mod intersections;
mod mesh;
#[cfg(test)]
#[path = "mesh_tests.rs"]
mod mesh_tests;
mod ray;
#[cfg(test)]
mod tests;

pub use intersections::{ray_aabb, ray_plane, ray_sphere, ray_triangle};
pub use mesh::{
    TriangleMeshRayHit, TriangleMeshRayQueryError, TriangleMeshRayQueryLimits, ray_triangle_mesh,
};
pub use ray::{Ray3, RayError, RayHit};
