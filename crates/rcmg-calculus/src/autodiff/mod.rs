//! 稀疏前向自动微分。

mod dual;
mod gradient;
mod jacobian;
mod scalar;
mod second_order;
mod second_order_eval;
mod sparse_hessian;

pub use dual::Dual64;
pub use gradient::{DerivativeEntry, SparseGradient};
pub use jacobian::{
    AutoDiffError, AutoDiffEvaluation, AutoDiffEvaluationError, evaluate_gradient,
    evaluate_value_and_jacobian, try_evaluate_value_and_jacobian,
};
pub use scalar::DifferentiableScalar;
pub use second_order::SecondOrderDual64;
pub use second_order_eval::{
    SecondOrderAutoDiffEvaluation, evaluate_value_jacobian_hessians,
    try_evaluate_value_jacobian_hessians,
};
pub use sparse_hessian::{HessianEntry, SparseHessian};
