//! CAD曲线求解策略；不拥有或重导出通用曲线。
mod admission;
mod bindings;
pub(crate) use bindings::{Shape,normal,weight};
mod contract;
mod parameters;
mod state;
pub use contract::CurveSolverState;
pub(crate) use state::project_curve_state;
