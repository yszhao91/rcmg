//! 微积分运算
//!
//! 提供数值计算能力：
//! - 数值微分（前向/中心/后向差分）
//! - 数值积分（梯形、辛普森、高斯求积）
//! - ODE 求解器（欧拉、RK4、自适应步长）
//! - 自动微分（前向模式、反向模式）

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod autodiff;
pub mod bounded_storage;
pub mod dae;
pub mod diff;
pub mod directional;
pub mod finite_difference;
pub mod hessian;
pub mod integrate;
pub mod ode;

pub use autodiff::{
    AutoDiffError, AutoDiffEvaluation, AutoDiffEvaluationError, DerivativeEntry,
    DifferentiableScalar, Dual64, HessianEntry, SecondOrderAutoDiffEvaluation, SecondOrderDual64,
    SparseGradient, SparseHessian, evaluate_gradient, evaluate_value_and_jacobian,
    evaluate_value_jacobian_hessians, try_evaluate_value_and_jacobian,
    try_evaluate_value_jacobian_hessians,
};
pub use dae::{
    BdfOrder, DaeLinearSolver, DaeOptions, DaeSample, DaeSolution, DaeSolveError, DaeSystem,
    DenseDaeLinearSolver, solve_bdf,
};
pub use diff::{backward_diff, central_diff, forward_diff, gradient, jacobian, second_derivative};
pub use directional::{
    DirectionalDerivativeError, DirectionalDerivativeReport, try_directional_derivatives,
};
pub use finite_difference::{
    FiniteDifferenceError, FiniteDifferenceEvaluationError, FiniteDifferenceOptions,
    FiniteDifferenceReport, FiniteDifferenceScheme, finite_difference_jacobian,
    try_finite_difference_jacobian,
};
pub use hessian::{
    FiniteDifferenceHessianReport, finite_difference_hessian, try_finite_difference_hessian,
};
pub use integrate::{adaptive_simpson, gauss_legendre_5, monte_carlo, simpson, trapezoidal};
pub use ode::{
    EventDirection, OdeEvent, OdeEventOccurrence, OdeOptions, OdeSample, OdeSolution,
    OdeSolveError, OdeTermination, solve_rk45,
};
