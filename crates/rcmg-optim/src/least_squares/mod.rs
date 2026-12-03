//! 面向工程求解器的非线性最小二乘框架。
//!
//! 提供 Newton、Gauss-Newton、Levenberg-Marquardt、Powell Dog-Leg
//! 与梯度下降，并统一收敛诊断、信赖域和回溯线搜索。

extern crate alloc;

mod engine;
mod jacobian;
mod linear;
mod loss;
mod model;
mod normal;
mod problem;
mod strategy;

pub use crate::solver_policy::{SolveIntent, SolverSelectionReason};
pub use engine::{
    LeastSquaresWorkspace, solve_least_squares, solve_least_squares_sparse,
    try_solve_least_squares, try_solve_least_squares_with_workspace,
};
pub use jacobian::{JacobianMatrix, SparseJacobian};
pub use linear::numerical_rank;
pub use loss::RobustLoss;
pub use model::{
    HessianEvaluationSource, IterationRecord, LeastSquaresConfig, LeastSquaresMethod,
    LeastSquaresResult, TerminationReason,
};
pub use problem::{LeastSquaresProblem, try_solve_least_squares_problem};

#[cfg(test)]
mod tests;
