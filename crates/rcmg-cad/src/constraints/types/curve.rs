//! 参数曲线数据、合法性与优化状态展开。

extern crate alloc;

mod definition;
mod editing;
mod endpoint;
mod evaluation;
#[cfg(test)]
mod evaluation_tests;
mod identity;
mod intersection;
mod offset;
mod parameters;
mod planar;
mod spline;
mod state;

pub use editing::{ClosedCurveSegment, CurveEditError};
pub use intersection::{CurveIntersection, LineParameterDomain};
pub use offset::CurveOffsetApproximation;

pub use definition::{CurveJet, ParametricCurve};
