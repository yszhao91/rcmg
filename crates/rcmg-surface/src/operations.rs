//! 曲面操作入口；求交唯一复用原intersection内核，查询及作者修改分开管理。
mod editing;
mod intersection;
mod queries;
pub use editing::{offset_surface, project_point_to_surface};
pub use intersection::{intersect_surfaces, intersect_surfaces_checked};
pub use queries::SurfaceOperations;
#[cfg(test)]
mod tests;
