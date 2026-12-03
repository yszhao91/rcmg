//! 有界线性互补问题及其数值求解器。

mod model;
mod pgs;

pub use model::{
    BoundedLcpError, BoundedLcpProblem, BoundedLcpSolution, ProjectedGaussSeidelOptions,
};
pub use pgs::solve_bounded_lcp;
