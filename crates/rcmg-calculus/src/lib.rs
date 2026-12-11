//! 微分、积分及有终止报告的动力系统求解。
//!
//! 包含便捷差分/积分、checked Jacobian/Hessian/方向差分、
//! 稀疏前向一/二阶自动微分、RK45 事件定位和 BDF DAE；
//! 当前不提供反向模式 tape；实际可选模块以所用版本的 Cargo features 为准。
//! 各入口的数值范围、误差与停止合同不同，不能把旧便捷函数
//! 等同于返回 Result 和诊断报告的 checked 接口。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

pub mod autodiff;
pub mod bounded_storage;
pub mod dae;
pub mod diff;
pub mod directional;
pub mod finite_difference;
#[cfg(feature = "fft")]
pub mod fourier;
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
pub use integrate::{
    FixedRule, adaptive_simpson, gauss_legendre_5, integrate_fixed_with, monte_carlo,
    monte_carlo_with, simpson, trapezoidal,
};
pub use ode::{
    EventDirection, OdeEvent, OdeEventOccurrence, OdeOptions, OdeSample, OdeSolution,
    OdeSolveError, OdeTermination, solve_rk45,
};
