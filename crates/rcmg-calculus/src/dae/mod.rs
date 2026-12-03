//! 隐式微分代数方程求解。

mod bdf;
mod linear;
mod model;
mod system;

pub use bdf::solve_bdf;
pub use linear::DenseDaeLinearSolver;
pub use model::{BdfOrder, DaeOptions, DaeSample, DaeSolution, DaeSolveError};
pub use system::{DaeLinearSolver, DaeSystem};
