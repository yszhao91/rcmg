//! 曲线求交的统一入口。曲线对返回覆盖报告；旧平面/自交边界分别保留说明。
mod bounds;
mod pair;
mod plane;
mod refine;
mod self_intersection;
#[cfg(test)]
mod tests;
mod types;
pub use pair::{curve_curve_intersection, curve_curve_intersection_with_options};
pub use plane::curve_plane_intersection;
pub use self_intersection::curve_self_intersection;
pub use types::{
    CurveIntersectionError, CurveIntersectionOptions, CurveIntersectionReport, IntersectionPoint,
    IntersectionType, UnresolvedCurveRegion, UnresolvedReason,
};
