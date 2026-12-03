//! 对应精确截面之间的程序化放样求值与网格化。

mod evaluation;
mod interpolation;

pub(super) use evaluation::{LoftEvaluationContext, evaluate_surface_geometry, tessellate};
pub(super) use interpolation::evaluate_rail;
