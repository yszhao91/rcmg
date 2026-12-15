//! 原生参数曲线的唯一数据与数学Owner；位置m，角度rad，参数域见各表示。
mod analytic_offset;
mod arc_projection;
pub use arc_projection::{ArcProjection, ArcProjectionError, ArcProjectionLocation};
pub(crate) mod bounds;
mod certification;
mod circular;
mod control;
mod definition;
mod editing;
mod endpoint;
mod evaluation;
#[cfg(test)]
mod evaluation_tests;
mod identity;
mod intersection;
mod mapping;
mod metric;
mod numeric;
mod offset;
mod planar_interval;
mod spline;
mod state;
pub(crate) use state::parameter_in_domain;
mod validation;

pub use definition::ParametricCurve;
pub use editing::{ClosedCurveSegment, CurveEditError};
pub use offset::{CubicOffsetOptions, CurveOffsetApproximation};
