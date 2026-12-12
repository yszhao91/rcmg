//! 曲线求交的统一入口。曲线对/平面共用覆盖报告；旧分段自交的未完成域显式保留。
mod bounds;
mod pair;
mod plane;
mod refine;
pub(crate) use refine::refine_from_seed;
mod self_intersection;
#[cfg(test)]
mod tests;
mod types;
pub use pair::{curve_curve_intersection, curve_curve_intersection_with_options};
pub use plane::{curve_plane_intersection, curve_plane_intersection_with_options};
pub use self_intersection::curve_self_intersection;
pub use types::{
    CurveIntersectionError, CurveIntersectionOptions, CurveIntersectionReport, IntersectionPoint,
    IntersectionType, UnresolvedCurveRegion, UnresolvedReason,
};
