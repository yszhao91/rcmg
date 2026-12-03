//! 面/曲面求交适配；无限支撑关系与有限参数域分别返回。
mod plane_surface;
mod planes;
#[cfg(test)]
mod tests;
mod types;
pub use plane_surface::intersect_plane_surface;
pub use planes::{intersect_faces, intersect_planes};
pub use types::{FaceIntersection, IntersectionCurve};
