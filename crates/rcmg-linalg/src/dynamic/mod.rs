//! 动态维稠密线性代数。

mod cholesky;
mod damped_least_squares;
mod matrix;
mod pivoted_qr;
mod qr;
mod saddle_point;
mod solver;
mod svd;

pub use cholesky::DenseCholesky;
pub use damped_least_squares::{DampedLeastSquaresError, solve_damped_least_squares};
pub use matrix::{DenseMatrix, DenseVector, LinearAlgebraError};
pub use pivoted_qr::DensePivotedQr;
pub use qr::DenseQr;
pub use saddle_point::{SaddlePointError, SaddlePointOptions, solve_saddle_point_system};
pub use solver::{
    DenseLu, LinearSolveAlgorithm, LinearSolveOptions, LinearSolveReport, solve_least_squares,
    solve_linear_system,
};
pub use svd::{DenseSvd, DenseSvdOptions};
