//! # rcmg-linalg
//!
//! 线性代数核心模块，提供矩阵分解、特征值求解等高级线性代数功能。
//!
//! ## 功能模块
//!
//! - `lu`: LU 分解与线性方程组求解
//! - `qr`: QR 分解与最小二乘问题
//! - `svd`: 奇异值分解（SVD）
//! - `eigen`: 特征值与特征向量求解
//! - `dynamic`: 动态维稠密矩阵、分解、求解与诊断
//!
//! ## 示例
//!
//! ```
//! use rcmg_linalg::lu::LUDecomposition3;
//! use rcmg_core::{Mat3, XYZ};
//!
//! let matrix = Mat3::from_cols(
//!     XYZ::new(2.0, 4.0, 8.0),
//!     XYZ::new(1.0, 3.0, 7.0),
//!     XYZ::new(1.0, 3.0, 9.0),
//! );
//!
//! let lu = LUDecomposition3::decompose(matrix).unwrap();
//! ```

extern crate alloc;

mod adaptive_least_squares;
mod finite;
mod spectral;
pub use spectral::{SpectralDiagnostics, SpectralError};

pub mod dynamic;
pub mod eigen;
pub mod generic;
pub mod jacobian;
pub mod jacobian_trait;
pub mod lu;
pub mod numerical_jacobian;
pub mod qr;
pub mod rank;
pub mod small_system;
pub mod sparse;
pub mod structure_catalog;
pub mod svd;

pub use adaptive_least_squares::{
    AdaptiveLeastSquaresError, AdaptiveLeastSquaresMethod, AdaptiveLeastSquaresOptions,
    AdaptiveLeastSquaresReason, AdaptiveLeastSquaresReport, solve_adaptive_damped_least_squares,
};

pub use dynamic::{
    DampedLeastSquaresError, DenseCholesky, DenseLu, DenseMatrix, DensePivotedQr, DenseQr,
    DenseSvd, DenseSvdOptions, DenseVector, LinearAlgebraError, LinearSolveAlgorithm,
    LinearSolveOptions, LinearSolveReport, SaddlePointError, SaddlePointOptions,
    solve_damped_least_squares, solve_least_squares, solve_linear_system,
    solve_saddle_point_system,
};
pub use eigen::{Eigen2, Eigen3};
pub use generic::{GenericLinearSolveError, GenericLinearSolveReport, solve_generic_linear_system};
pub use jacobian::{Jacobian3, Jacobian6};
pub use jacobian_trait::JacobianMatrix;
pub use lu::{LUDecomposition3, LUDecomposition4};
pub use numerical_jacobian::NumericalJacobian;
pub use qr::{QRDecomposition3, QRDecomposition4};
pub use rank::{
    DenseRankError, DenseRankEstimate, DenseRankOptions, DenseRankReport, analyze_dense_rank,
    estimate_dense_rank,
};
pub use small_system::{
    NormalEquation3Error, NormalEquation3Options, NormalEquation3Report, solve_normal_equations_3,
};
pub use sparse::{
    BlockCsrMatrix, CooMatrix, CscMatrix, CsrMatrix, IdentityPreconditioner, Ilu0Preconditioner,
    IncompleteCholesky0, IterativeAlgorithm, IterativeSolveOptions, IterativeSolveReport,
    IterativeTermination, JacobiPreconditioner, LinearOperator, LsqrOptions, LsqrReport,
    LsqrTermination, MatrixFreeOperator, Preconditioner, SchurComplementOptions,
    SchurComplementReport, SchurEliminationBlock, SchurReducedSolver, SparseEntry, SparseLdlt,
    SparseLdltOptions, SparseLdltReport, SparseMatrixError, SparseOrdering, SparsePreconditioner,
    SparsePreconditionerMethod, SparseSelectionReason, SparseSolveMethod, SparseSolveOptions,
    SparseSolveReport, SparseSolveWorkspace, SparseSymbolicAnalysis, SparseSystemKind,
    SymmetricPermutation, SymmetricStorage, TransposeLinearOperator, VariableBlockCsrMatrix,
    VariableBlockEliminationOptions, VariableBlockEliminationPlan, VariableBlockSchurOptions,
    VariableBlockSchurReport, analyze_sparse_symmetric_pattern, analyze_variable_block_elimination,
    assemble_weighted_sparse_gram, assemble_weighted_variable_block_gram,
    build_sparse_preconditioner, minimum_degree_ordering, scale_sparse_symmetric,
    scale_variable_block_symmetric, shift_sparse_diagonal, shift_variable_block_diagonal,
    solve_bicgstab, solve_block_schur, solve_conjugate_gradient, solve_gmres, solve_lsqr,
    solve_sparse_saddle_point_system, solve_sparse_system, solve_sparse_system_with_workspace,
    solve_variable_block_schur, solve_variable_block_schur_with_plan,
};
pub use structure_catalog::{
    LINALG_LEAF_STRUCTURE_CATALOG, LINALG_STRUCTURE_CATALOG, LinearAlgebraStructureDescriptor,
};
pub use svd::SVD3;
