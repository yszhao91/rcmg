//! 精确拉伸的原公开入口；DTO、构造和参数曲线按职责装配。
extern crate alloc;
mod curves;
mod loop_build;
mod operation;
pub(crate) mod periodic;
mod profile_edge;
mod types;
pub use operation::extrude_exact_regions;
pub(crate) use operation::extrude_exact_regions_with_boundary;
pub use types::*;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod periodic_tests;
