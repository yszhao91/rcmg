//! 优化算法
//!
//! 提供数值优化能力：
//! - 无约束优化（梯度下降、牛顿法、BFGS）
//! - 约束优化（拉格朗日乘子、KKT 条件）
//! - 方程求解（牛顿迭代、二分法、Levenberg-Marquardt）
//! - 曲线拟合（最小二乘、RANSAC）

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod bfgs;
pub mod constrained;
pub mod gradient_descent;
pub mod hierarchical;
pub mod least_squares;
pub mod levenberg_marquardt;
pub mod local_refinement;
pub mod solver_policy;

pub use bfgs::BFGS;
pub use constrained::{
    ConstrainedConfig, ConstrainedEvaluation, ConstrainedEvaluationError, ConstrainedIteration,
    ConstrainedMethod, ConstrainedProblem, ConstrainedResult, ConstrainedSolveError,
    ConstrainedTermination, VariableBounds, solve_constrained,
};
pub use gradient_descent::{GradientDescent, NewtonMethod};
pub use hierarchical::{
    HierarchicalConfig, HierarchicalEvaluation, HierarchicalEvaluationError, HierarchicalIteration,
    HierarchicalLeastSquaresProblem, HierarchicalResult, HierarchicalSolveError,
    HierarchicalTermination, solve_hierarchical,
};
pub use least_squares::{
    IterationRecord, LeastSquaresConfig, LeastSquaresMethod, LeastSquaresProblem,
    LeastSquaresResult, LeastSquaresWorkspace, RobustLoss, TerminationReason, solve_least_squares,
    try_solve_least_squares, try_solve_least_squares_problem,
    try_solve_least_squares_with_workspace,
};
pub use levenberg_marquardt::LevenbergMarquardt;
pub use local_refinement::{
    LocalRefinement2Options, LocalRefinement2Result, LocalRefinementError,
    LocalRefinementTermination, solve_bounded_least_squares_2,
};
pub use solver_policy::{
    AutomaticSolverPolicy, SolveIntent, SolverDecision, SolverProblemProfile, SolverSelectionReason,
};
