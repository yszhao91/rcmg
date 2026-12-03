//! 常微分方程、自适应积分与事件定位。

mod model;
mod rk45;

pub use model::{
    EventDirection, OdeEvent, OdeEventOccurrence, OdeOptions, OdeSample, OdeSolution,
    OdeSolveError, OdeTermination,
};
pub use rk45::solve_rk45;
