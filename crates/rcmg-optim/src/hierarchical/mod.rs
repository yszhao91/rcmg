//! 非线性分层最小二乘。
//!
//! 每一级只在更高优先级线性化 Jacobian 的右零空间中求解。一级通常表示必须满足的
//! 几何方程，后续级别可表示交互目标、形状保持或其他软目标。

mod model;
mod problem;
mod solver;

pub use model::{
    HierarchicalConfig, HierarchicalIteration, HierarchicalResult, HierarchicalSolveError,
    HierarchicalTermination,
};
pub use problem::{
    HierarchicalEvaluation, HierarchicalEvaluationError, HierarchicalLeastSquaresProblem,
};
pub use solver::solve_hierarchical;

#[cfg(test)]
mod tests;
