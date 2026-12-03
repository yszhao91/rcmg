//! 通用非线性约束优化。
//!
//! 等式统一表示为 `h(x)=0`，不等式统一表示为 `g(x)<=0`。SQP 与增广拉格朗日共享
//! 问题契约、BFGS 曲率模型、边界投影、线搜索和求解报告。

mod linear;
mod model;
mod problem;
mod solver;

pub use model::{
    ConstrainedConfig, ConstrainedIteration, ConstrainedMethod, ConstrainedResult,
    ConstrainedSolveError, ConstrainedTermination, VariableBounds,
};
pub use problem::{ConstrainedEvaluation, ConstrainedEvaluationError, ConstrainedProblem};
pub use solver::solve_constrained;

#[cfg(test)]
mod tests;
