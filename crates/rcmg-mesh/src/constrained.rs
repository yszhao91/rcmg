//! 原子化PSLG的唯一约束三角化适配；域/来源是调用者中性事实，不依赖CAD。
mod api;
mod backend;
mod domains;
mod output;
mod qualification;
mod route;
#[cfg(test)]
mod tests;
mod types;
pub use api::{triangulate_planar_constraints, triangulate_planar_constraints_with_work};
pub(crate) use route::{ConstraintExclusion, ConstraintRoute, finish_polygon, prepare_polygon};
pub use types::{
    PlanarConstrainedTriangle, PlanarConstraint, PlanarConstraintError, PlanarConstraintLimits,
    PlanarConstraintUse, PlanarConstraintWorkError,
};
